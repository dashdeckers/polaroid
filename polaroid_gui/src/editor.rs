//! The editor: the file, what its workers told of it, and what is shown of both.

mod ask;
mod collect;
mod file;
mod message;
mod view;

use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;
use std::{iter, mem};

use polaroid_core::{Document, FrameId};
use polaroid_edit::{Edit, List, apply};
use polaroid_iced::Help;
use polaroid_iced::theme::{DARK, LIGHT, Scheme};
use polaroid_work::{Answer, Ask};

pub use self::collect::Mode;
pub use self::message::Message;
use self::message::{DELAY, LEAST, STEP, STOPPED};
use crate::card::{self, Instruction, Typing};
use crate::{File, Keys, Shown, Told, Undo};

/// The editor: the file, what the workers told, and what follows from both.
pub struct Editor {
    /// The file as it stands now; replaced whole by every edit.
    document: Arc<Document>,
    /// The count of edits a check reads; a question carries it, and its answer brings it back.
    revision: u64,
    file: File,
    keys: Keys,
    undo: Undo,
    told: Told,
    /// Whether a check is out at the worker, so that no second one is asked beside it.
    is_checking: bool,
    /// Whether a collect is out at the runner.
    is_collecting: bool,
    mode: Mode,
    /// How long Delay waits after the check of the newest file.
    delay: Duration,
    /// The file that a collect was asked of last, and the frames asked of it.
    ran: Option<(u64, Vec<FrameId>)>,
    /// What follows from the file and the answers; made again when either changes.
    shown: Shown,
    /// What is typed into a field of a card and the file does not hold.
    typing: Option<Typing>,
    /// The latest thing to tell at the foot of the window, as why an edit was refused, until
    /// an edit is made.
    said: Option<String>,
    /// Why the worker is lost, if it is: nothing is checked from then on.
    lost: Option<String>,
    scheme: &'static Scheme,
    help: Help,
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
            file: File::new(path, allow, &document),
            undo: Undo::default(),
            document,
            revision: 0,
            told: Told::default(),
            is_checking: false,
            is_collecting: false,
            mode: Mode::default(),
            delay: DELAY,
            ran: None,
            shown: Shown::default(),
            typing: None,
            said: None,
            lost: None,
            scheme: &LIGHT,
            help: Help::default(),
        };
        editor.show();
        let asks = iter::once(editor.opens()).chain(editor.ask());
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
            Message::New => asks = self.replace(File::empty(), None),
            Message::Loaded(Some(path)) => asks = self.load(path),
            Message::Named(Some(path)) => asks.push(self.name(path)),
            // a file with no place is named first, which the program asks for
            Message::Save => self.save(),
            Message::Load | Message::Loaded(None) | Message::Named(None) => {}
            Message::Undo => self.go(true),
            Message::Redo => self.go(false),
            Message::Mode(mode) => self.mode = mode,
            Message::Help => self.help = Help(!self.help.0),
            Message::Scheme => {
                self.scheme = match self.scheme.is_dark {
                    true => &LIGHT,
                    false => &DARK,
                };
            }
            // a check that is out and never answered is asked again, beside it
            Message::Check => self.is_checking = false,
            Message::Wait(steps) => self.wait(steps),
            Message::Run => asks.extend(self.run()),
            // a wait counts only for the file that stands, in the mode it was begun in
            Message::Waited(revision) => {
                let is_awaited = self
                    .waits()
                    .is_some_and(|(_, awaited)| awaited == revision);
                if is_awaited {
                    asks.extend(self.run());
                }
            }
            Message::Stop => {
                // so that the same collect does not start again by itself
                self.mode = Mode::Manual;
                self.said = Some(STOPPED.to_owned());
                self.end();
            }
            Message::Clear => self.end(),
            Message::Reload => {
                self.end();
                asks.extend(self.run());
            }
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
        asks.extend(self.live());
        asks
    }

    /// Forgets what the runner told and held, as its process is ended.
    fn end(&mut self) {
        self.is_collecting = false;
        self.told.forget();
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
                let before = mem::replace(&mut self.document, Arc::new(applied.document));
                self.undo
                    .step(before, &self.keys, edit.place());
                self.keys
                    .follow(&applied.came);
                self.revision += u64::from(!edit.is_ui_alone());
            }
        }
    }

    /// Goes a step back in the edits, or forward again, and the file it brings is checked anew.
    fn go(
        &mut self,
        is_back: bool,
    ) {
        let is_gone = self
            .undo
            .go(is_back, &mut self.document, &mut self.keys);
        self.revision += u64::from(is_gone);
    }

    /// Makes what is shown again, from the file and what the workers told.
    fn show(&mut self) {
        let keys = self
            .keys
            .of(&List::File);
        self.shown = Shown::new(&self.document, keys, &self.told, self.revision);
    }
}
