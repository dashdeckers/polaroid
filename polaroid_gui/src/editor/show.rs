//! What the editor shows: made again from the file, the canvas and what the workers told.

use super::Editor;
use crate::{Canvas, Shown, glass};

impl Editor {
    /// Returns what it shows now of the file and of what the workers told.
    pub fn shown(&self) -> &Shown {
        &self.shown
    }

    /// Returns what the canvas shows: the file, or a group.
    pub fn canvas(&self) -> &Canvas {
        &self.canvas
    }

    /// Returns the glass, which says what it rings each card by.
    pub fn glass(&self) -> &glass::State {
        &self.glass
    }

    /// Makes what is shown again, from the file and what the workers told.
    pub(super) fn show(&mut self) {
        let known = self
            .told
            .known
            .as_ref();
        // a canvas whose card or group is gone gives way to the nearest out of it that is left
        let (list, nodes) = loop {
            match self
                .canvas
                .nodes(&self.document, known)
            {
                Some(shown) => break shown,
                None => self.canvas = self.canvas.out(),
            }
        };
        self.keys
            .know(&list, nodes.len());
        self.shown = Shown::new(
            &self.document,
            &self.canvas,
            &self.ticked,
            &self.keys,
            &self.told,
            self.revision,
        );
        // a card that is gone is selected no more
        let cards = &self.shown.cards;
        self.selected
            .retain(|key| cards.contains_key(key));
    }
}
