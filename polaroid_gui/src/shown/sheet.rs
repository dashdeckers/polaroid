//! The sheet that a note shows in place of its tile.

use iced::Size;
use polaroid_core::Node;
use polaroid_iced::theme::{DARK, LIGHT};

use super::Given;
use crate::sheet::{PAD, markup};
use crate::theme::tile;
use crate::{Picture, catalog};

/// The sheet of a note: what it is set of, and its picture once that came.
#[derive(Clone, Debug, PartialEq)]
pub struct Sheet {
    /// The Typst it is set of, by which the editor holds its picture.
    pub markup: String,
    /// How wide its page is, in points.
    pub width: f32,
    /// Its picture, or why Typst refuses it; none while it is on its way.
    pub set: Option<Result<Picture, String>>,
}

impl Sheet {
    /// Returns the sheet of `node` as it is `given`; none for a node whose block is no note.
    pub(super) fn new(
        node: &Node,
        given: &Given,
    ) -> Option<Sheet> {
        let typst = node.args["typst"]
            .as_str()
            .unwrap_or_default();
        // as the block reads it: 400 where it says none, and from 160 to 960
        let width = node.args["width"]
            .as_f64()
            .unwrap_or(400.0)
            .clamp(160.0, 960.0) as f32;
        let scheme = match given.chosen.is_dark {
            true => &DARK,
            false => &LIGHT,
        };
        let markup = markup(typst, width, scheme);
        let set = given
            .told
            .sheets
            .get(&markup)
            .cloned()
            .flatten();
        catalog::is_sheet(&node.block).then_some(Sheet { markup, width, set })
    }

    /// Returns how large it lies: as wide as its page with the room around it, and as tall as
    /// its picture makes it, or as a tile until that came.
    pub fn size(&self) -> Size {
        let tall = match &self.set {
            Some(Ok(picture)) => self.width * picture.tall() + 2.0 * PAD,
            _ => tile::SIZE.height,
        };
        Size::new(self.width + 2.0 * PAD, tall)
    }
}
