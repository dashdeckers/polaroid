//! What the editor shows: made again from the file, the canvas and what the workers told.

use std::mem;

use iced::Point;
use polaroid_iced::View;

use super::{Editor, Mode};
use crate::theme::tile::EDGE;
use crate::{Canvas, Lies, Shown, glass};

impl Editor {
    /// Returns what it shows now of the file and of what the workers told.
    pub fn shown(&self) -> &Shown {
        &self.shown
    }

    /// Returns what the canvas shows: the file, or a group.
    pub fn canvas(&self) -> &Canvas {
        &self.chosen.canvas
    }

    /// Returns where the canvas is panned and zoomed to.
    pub fn board(&self) -> View {
        self.boards
            .get(&self.chosen.canvas)
            .copied()
            .unwrap_or_default()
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
                .chosen
                .canvas
                .nodes(&self.document, known)
            {
                Some(shown) => break shown,
                None => {
                    self.chosen.canvas = self
                        .chosen
                        .canvas
                        .out()
                }
            }
        };
        self.keys
            .know(&list, nodes.len());
        (self.chosen.is_dark, self.chosen.is_live) = (self.scheme.is_dark, self.mode == Mode::Live);
        self.shown = mem::take(&mut self.shown).after(
            &self.document,
            &self.chosen,
            &self.keys,
            &self.told,
            self.revision,
        );
        let (canvas, shown) = (&self.chosen.canvas, &self.shown);
        // what is further out is shown again as it was left, and what is left for it is forgotten
        let way = canvas.way();
        self.boards
            .retain(|canvas, _| way.contains(canvas));
        self.boards
            .entry(canvas.clone())
            .or_insert_with(|| {
                let cards = shown
                    .cards
                    .values()
                    .map(|card| card.bounds);
                let all = cards.reduce(|all, bounds| all.union(&bounds));
                all.map_or_else(View::default, |all| View {
                    pan: Point::new(EDGE, EDGE) - all.position(),
                    zoom: 1.0,
                })
            });
        self.selected
            .retain(|lies| match lies {
                Lies::Card(key) => {
                    shown
                        .cards
                        .contains_key(key)
                        && shown.base(*key) == *key
                }
                Lies::Chip(name) => shown
                    .chips
                    .contains_key(name),
            });
    }
}
