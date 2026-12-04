//! What the window's look knows of a pipeline, which the toolkit's theme does not.

use iced::Color;
use polaroid_iced::theme::Scheme;

use crate::Status;

/// Returns the colour of the ring of a card whose node stands so, or none where it has no ring.
pub fn ring(
    status: Status,
    scheme: &Scheme,
) -> Option<Color> {
    match status {
        Status::Unknown => None,
        Status::Checked => Some(scheme.pale(scheme.success.color)),
        Status::Faulty => Some(scheme.pale(scheme.error.color)),
    }
}

/// The size of a tile, and where a node that has no place yet is drawn.
pub mod tile {
    use iced::Size;
    use polaroid_iced::theme::{control, extent, spacing};

    /// A tile: a square for its plate and its lines, widened by the column of its controls.
    pub const SIZE: Size = Size::new(extent::S + spacing::S + control::S, extent::S);
    /// Where the first tile lies from the corner, and the room beside and below each.
    pub const EDGE: f32 = 20.0;
    pub const BESIDE: f32 = 80.0;
    pub const BELOW: f32 = 40.0;
    /// The room around what a tile holds, and between its plate and the column of its controls.
    pub const PAD: f32 = spacing::M;
    pub const GAP: f32 = spacing::S;
    /// The plate: what the tile leaves beside the column of controls, and as tall as the column.
    pub const PLATE: Size = Size::new(
        SIZE.width - 2.0 * PAD - GAP - control::S,
        3.0 * control::S + 2.0 * spacing::XXS,
    );
}
