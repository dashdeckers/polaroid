//! The chips of the canvas: entries of the sidebar that lie among the cards.

use iced::{Rectangle, Size};
use indexmap::IndexMap;
use polaroid_core::{Document, Name};
use polaroid_iced::theme::{font, size};
use polaroid_iced::width_of;
use serde_json::Value;

use super::places::said;
use crate::theme::chip::{GAP, HEIGHT, PAD};
use crate::theme::tile;

/// An expression or a value that lies on the canvas.
#[derive(Clone, Debug, PartialEq)]
pub struct Chip {
    /// Where it lies while it is closed: as wide as what it shows, and no wider than a tile.
    pub bounds: Rectangle,
    /// What a value holds on one line, which it shows beside its name; none is an expression.
    pub held: Option<String>,
}

/// Returns the chip of each expression and value that `document` places on the canvas.
pub fn chips(document: &Document) -> IndexMap<Name, Chip> {
    let chip = |(name, at): (&String, &Value)| {
        let name = Name::from(name.as_str());
        // a value shows what it holds beside its name
        let held = match document
            .expressions
            .contains_key(&name)
        {
            true => None,
            false => Some(
                document
                    .values
                    .get(&name)?
                    .to_string(),
            ),
        };
        let beside = held
            .as_ref()
            .map_or(0.0, |held| GAP + width_of(held, size::TEXT, font::MONO));
        // a point more than it measures, so that no rounding cuts its name short
        let width = width_of(name.as_str(), size::TEXT, font::SANS) + beside + 2.0 * PAD + 1.0;
        let size = Size::new(width.min(tile::SIZE.width), HEIGHT);
        let chip = Chip {
            bounds: Rectangle::new(said(at)?, size),
            held,
        };
        Some((name, chip))
    };
    document.ui["chips"]
        .as_object()
        .into_iter()
        .flatten()
        .filter_map(chip)
        .collect()
}
