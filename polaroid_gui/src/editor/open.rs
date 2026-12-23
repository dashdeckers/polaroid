//! The editor as a file opens in it.

use std::iter;
use std::path::PathBuf;
use std::sync::Arc;

use polaroid_core::Document;
use polaroid_iced::theme::LIGHT;
use polaroid_iced::{Help, View};
use polaroid_work::Ask;

use super::message::DELAY;
use super::{Editor, Mode, Rate};
use crate::{File, Keys, Shown, Told, Undo, card, carry, glass, history, sidebar, tags};

impl Editor {
    /// Opens `document` of the file at `path`, `allow` allowed: returns it and what it asks first.
    pub fn open(
        document: Arc<Document>,
        path: Option<PathBuf>,
        allow: Vec<String>,
    ) -> (Editor, Vec<Ask>) {
        let mut editor = Editor {
            keys: Keys::new(&document),
            history: history::State::default(),
            file: File::new(path, allow, &document),
            undo: Undo::default(),
            document,
            revision: 0,
            told: Told::default(),
            is_checking: false,
            is_collecting: false,
            rate: Rate::default(),
            mode: Mode::default(),
            delay: DELAY,
            ran: None,
            shown: Shown::default(),
            typing: None,
            said: None,
            lost: None,
            scheme: &LIGHT,
            help: Help::default(),
            sidebar: sidebar::State::default(),
            tags: tags::State::default(),
            glass: glass::State::default(),
            chain: card::chain::State::default(),
            carry: carry::State::default(),
            peek: None,
            board: View::default(),
            menu: None,
            selected: Default::default(),
            chosen: Default::default(),
            clipboard: Default::default(),
        };
        editor.look();
        editor.show();
        let asks = iter::once(editor.opens()).chain(editor.ask());
        let asks = asks.collect();
        (editor, asks)
    }

    /// Returns the file as it stands now.
    pub fn document(&self) -> &Arc<Document> {
        &self.document
    }
}
