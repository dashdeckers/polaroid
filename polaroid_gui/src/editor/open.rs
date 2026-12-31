//! The editor as a file opens in it.

use std::path::PathBuf;
use std::sync::Arc;

use iced::Point;
use polaroid_core::Document;
use polaroid_edit::Came;
use polaroid_iced::Help;
use polaroid_iced::theme::LIGHT;

use super::message::DELAY;
use super::said::Said;
use super::{Deed, Editor, Mode, Rate};
use crate::shown::placed;
use crate::{File, Keys, Shown, Told, Undo, card, carry, glass, sidebar, tags};

impl Editor {
    /// Opens `document` of the file at `path`, `allow` allowed: returns it and what the program
    /// does first. Each node has a place from then on.
    pub fn open(
        mut document: Arc<Document>,
        path: Option<PathBuf>,
        allow: Vec<String>,
    ) -> (Editor, Vec<Deed>) {
        placed(Arc::make_mut(&mut document), &Came::default());
        let mut editor = Editor {
            keys: Keys::new(&document),
            file: File::new(path, allow, &document),
            undo: Undo::default(),
            document,
            revision: 0,
            newest: 0,
            told: Told::default(),
            checking: None,
            is_collecting: false,
            rate: Rate::default(),
            mode: Mode::default(),
            delay: DELAY,
            shown: Shown::default(),
            typing: None,
            said: Said::default(),
            lost: None,
            scheme: &LIGHT,
            help: Help::default(),
            sidebar: sidebar::State::default(),
            tags: tags::State::default(),
            glass: glass::State::default(),
            chain: card::chain::State::default(),
            carry: carry::State::default(),
            peek: None,
            boards: Default::default(),
            aimed: Point::ORIGIN,
            open: None,
            selected: Default::default(),
            chosen: Default::default(),
            clipboard: Default::default(),
        };
        editor.show();
        let mut deeds = vec![Deed::Ask(editor.opens())];
        deeds.extend(editor.ask());
        deeds.extend(editor.sets());
        (editor, deeds)
    }

    /// Returns the file as it stands now.
    pub fn document(&self) -> &Arc<Document> {
        &self.document
    }
}
