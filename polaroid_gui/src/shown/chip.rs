//! The chips of the canvas: entries of the sidebar that lie among the cards.

use iced::{Rectangle, Size};
use indexmap::IndexMap;
use polaroid_builtins::Methods;
use polaroid_chain::text;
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
    /// What it holds on one line, which a value shows beside its name and an expression says
    /// while the cursor rests on it.
    pub text: String,
    pub is_value: bool,
}

/// Returns the chip of each expression and value that `document` places on the canvas.
pub fn chips(
    document: &Document,
    methods: &Methods,
) -> IndexMap<Name, Chip> {
    let chip = |(name, at): (&String, &Value)| {
        let name = Name::from(name.as_str());
        let expression = document
            .expressions
            .get(&name)
            .map(|expr| (text(methods, expr), false));
        let value = document
            .values
            .get(&name)
            .map(|value| (value.to_string(), true));
        let (text, is_value) = expression.or(value)?;
        // a value shows what it holds beside its name
        let held = match is_value {
            true => GAP + width_of(&text, size::TEXT, font::MONO),
            false => 0.0,
        };
        // a point more than it measures, so that no rounding cuts its name short
        let width = width_of(name.as_str(), size::TEXT, font::SANS) + held + 2.0 * PAD + 1.0;
        let size = Size::new(width.min(tile::SIZE.width), HEIGHT);
        let chip = Chip {
            bounds: Rectangle::new(said(at)?, size),
            text,
            is_value,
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
