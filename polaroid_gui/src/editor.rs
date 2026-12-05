//! The editor: the file, what its workers told of it, and what is shown of both.

use std::iter;
use std::path::PathBuf;
use std::sync::Arc;

use iced::widget::{column, container, text};
use iced::{Element, Fill, Widget};
use polaroid_core::Document;
use polaroid_edit::{Around, Edit, List, apply};
use polaroid_iced::theme::{self, LIGHT, Scheme, size, spacing};
use polaroid_work::{Answer, Ask, Check, Known};

use crate::card::{self, Typing};
use crate::{Key, Keys, Shown, canvas};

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

/// The answers the editor holds: what the file's surroundings offer, and the newest check.
#[derive(Default)]
struct Told {
    known: Option<Known>,
    check: Option<Check>,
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
}

impl Told {
    /// Returns what surrounds the file, by which an edit is judged: nothing until it is known.
    fn around(&self) -> Around {
        let around = |known: &Known| Around {
            blocks: known
                .blocks
                .keys()
                .cloned()
                .collect(),
            groups: known
                .groups
                .iter()
                .map(|(name, group)| (name.as_str().into(), group.clone()))
                .collect(),
        };
        self.known
            .as_ref()
            .map(around)
            .unwrap_or_default()
    }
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

    /// Takes in what happened, makes what is shown follow it, and returns what to ask a worker.
    pub fn update(
        &mut self,
        message: Message,
    ) -> Vec<Ask> {
        match message {
            Message::Told(Ok(Answer::Known(known))) => self.told.known = Some(known),
            // a check of an older file is shown until that of the newest comes, which is asked now
            Message::Told(Ok(Answer::Checked(check))) => {
                self.told.check = Some(check);
                self.is_checking = false;
            }
            Message::Told(Ok(_)) => return Vec::new(),
            Message::Told(Err(why)) => self.lost = Some(why),
            Message::Edit(edit) => self.edit(&edit),
            Message::Card(key, message) => {
                // a card that is gone by the time its message comes says nothing
                let card = self
                    .shown
                    .cards
                    .get(&key);
                let edit = card.and_then(|card| card::update(&mut self.typing, key, card, message));
                if let Some(edit) = edit {
                    self.edit(&edit);
                }
            }
        }
        self.show();
        self.ask()
            .into_iter()
            .collect()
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

    /// Returns a check of the file as it stands, unless one is out or the newest held is of it.
    fn ask(&mut self) -> Option<Ask> {
        let is_checked = self
            .told
            .check
            .as_ref()
            .is_some_and(|check| check.revision == self.revision);
        if is_checked || self.is_checking {
            return None;
        }
        self.is_checking = true;
        Some(Ask::Check {
            revision: self.revision,
            document: Arc::clone(&self.document),
            // an open card shows what its node reads and gives, and any card may be laid open
            shown: self
                .document
                .nodes
                .iter()
                .map(|node| node.id.clone())
                .collect(),
        })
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
            canvas::view(&self.shown, &self.typing, self.scheme),
            foot
        ]
        .boxed()
    }

    /// Makes what is shown again, from the file and what the workers told.
    fn show(&mut self) {
        self.shown = Shown::new(
            &self.document,
            self.keys
                .of(&List::File),
            self.told
                .known
                .as_ref(),
            self.told
                .check
                .as_ref(),
        );
    }
}
