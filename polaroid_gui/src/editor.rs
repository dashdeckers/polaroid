//! The editor: the file, what its workers told of it, and what is shown of both.

mod ask;

use std::iter;
use std::path::PathBuf;
use std::sync::Arc;

use iced::widget::{column, container, text};
use iced::{Element, Fill, Widget};
use polaroid_core::Document;
use polaroid_edit::{Edit, List, apply};
use polaroid_iced::theme::{self, LIGHT, Scheme, size, spacing};
use polaroid_work::{Answer, Ask};

use crate::card::{self, Instruction, Typing};
use crate::{Key, Keys, Shown, Told, canvas, toolbar};

/// The editor: the file, what the workers told, and what follows from both.
pub struct Editor {
    /// The file as it stands now; replaced whole by every edit.
    document: Arc<Document>,
    /// The count of edits a check reads; a question carries it, and its answer brings it back.
    revision: u64,
    keys: Keys,
    told: Told,
    /// Whether a check is out at the worker, so that no second one is asked beside it.
    is_checking: bool,
    /// Whether a collect is out at the runner.
    is_collecting: bool,
    /// What follows from the file and the answers; made again when either changes.
    shown: Shown,
    /// What is typed into a field of a card and the file does not hold.
    typing: Option<Typing>,
    /// Why the newest edit was refused, for the foot of the window, until one is made.
    said: Option<String>,
    /// Why the worker is lost, if it is: nothing is checked from then on.
    lost: Option<String>,
    scheme: &'static Scheme,
}

/// What happens to the editor.
#[derive(Clone, Debug, PartialEq)]
pub enum Message {
    /// A worker answered, or is lost and why: it could not be started, or its answers ended.
    Told(Result<Answer, String>),
    /// A person changed the file.
    Edit(Edit),
    /// Something happened on the card of this key.
    Card(Key, card::Message),
    /// The button of the bar was pressed while it read Run.
    Run,
}

impl Editor {
    /// Opens `document` of the file at `path`, `allow` allowed: returns it and what it asks first.
    pub fn open(
        document: Arc<Document>,
        path: Option<PathBuf>,
        allow: Vec<String>,
    ) -> (Editor, Vec<Ask>) {
        let mut editor = Editor {
            keys: Keys::new(&document),
            document,
            revision: 0,
            told: Told::default(),
            is_checking: false,
            is_collecting: false,
            shown: Shown::default(),
            typing: None,
            said: None,
            lost: None,
            scheme: &LIGHT,
        };
        editor.show();
        let open = Ask::Open { file: path, allow };
        let asks = iter::once(open).chain(editor.ask());
        let asks = asks.collect();
        (editor, asks)
    }

    /// Returns the file as it stands now.
    pub fn document(&self) -> &Arc<Document> {
        &self.document
    }

    /// Returns what it shows now of the file and of what the workers told.
    pub fn shown(&self) -> &Shown {
        &self.shown
    }

    /// Takes in what happened, makes what is shown follow it, and returns what to ask a worker.
    pub fn update(
        &mut self,
        message: Message,
    ) -> Vec<Ask> {
        let mut asks = Vec::new();
        match message {
            Message::Told(Ok(answer)) => {
                let is_collected = matches!(answer, Answer::Collected { .. });
                self.is_checking &= !matches!(answer, Answer::Checked(_));
                self.is_collecting &= !is_collected;
                self.told
                    .take(answer);
                // a collect says what each frame is, and its rows are asked for a page at a time
                if is_collected {
                    asks = self.pages();
                }
            }
            Message::Told(Err(why)) => self.lost = Some(why),
            Message::Edit(edit) => self.edit(&edit),
            Message::Run => asks.extend(self.run()),
            Message::Card(key, message) => {
                // a card that is gone by the time its message comes says nothing
                let card = self
                    .shown
                    .cards
                    .get(&key);
                let told = card.and_then(|card| card::update(&mut self.typing, key, card, message));
                match told {
                    Some(Instruction::Edit(edit)) => self.edit(&edit),
                    Some(Instruction::Ask(ask)) => asks.push(ask),
                    None => {}
                }
            }
        }
        self.show();
        asks.extend(self.ask());
        asks
    }

    /// Makes `edit`, the one way the file changes; one that is refused is said and changes nothing.
    fn edit(
        &mut self,
        edit: &Edit,
    ) {
        let around = self.told.around();
        match apply(&self.document, &around, edit) {
            Err(why) => self.said = Some(why),
            Ok(applied) => {
                self.said = None;
                self.document = Arc::new(applied.document);
                self.keys
                    .follow(&applied.came);
                self.revision += u64::from(!edit.is_ui_alone());
            }
        }
    }

    /// Returns the window: the canvas, over a line for the latest thing to tell of the file.
    pub fn view(&self) -> Element<'_, Message> {
        let foot = [
            &self.said,
            &self.lost,
            &self.shown.foot,
        ]
        .into_iter()
        .find_map(Option::as_deref);
        let foot = text(foot.unwrap_or_default())
            .size(size::NOTE)
            .style(theme::text::error);
        let foot = container(foot)
            .padding(spacing::S)
            .width(Fill);
        column![
            toolbar::view(self.stage()),
            canvas::view(&self.shown, &self.typing, self.scheme),
            foot
        ]
        .boxed()
    }

    /// Makes what is shown again, from the file and what the workers told.
    fn show(&mut self) {
        let keys = self
            .keys
            .of(&List::File);
        self.shown = Shown::new(&self.document, keys, &self.told, self.revision);
    }
}
