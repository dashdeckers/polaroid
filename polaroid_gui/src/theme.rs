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
        // what ran is ringed in the full colour, and what was only checked in the pale one
        Status::Ran => Some(scheme.success.color),
        Status::Failed => Some(scheme.error.color),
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
    /// How far in from the corner of what the canvas shows a paste lies, and how far a card goes on
    /// that comes to lie on the corner of another: they overlap.
    pub const STEP: f32 = 40.0;
    /// The room around what a tile holds, and between its plate and the column of its controls.
    pub const PAD: f32 = spacing::M;
    pub const GAP: f32 = spacing::S;
    /// The plate: what the tile leaves beside the column of controls, and as tall as the column.
    pub const PLATE: Size = Size::new(
        SIZE.width - 2.0 * PAD - GAP - control::S,
        3.0 * control::S + 2.0 * spacing::XXS,
    );
    /// The most of a canvas that the icon on a plate shows: a tile a third of the plate wide.
    pub const ICON: f32 = PLATE.width / (3.0 * SIZE.width);
}

/// A chip of the canvas.
pub mod chip {
    use iced::Size;
    use polaroid_iced::theme::{control, extent, spacing};

    /// How tall a closed chip is, the room beside what it shows, and between its parts.
    pub const HEIGHT: f32 = control::S + 2.0 * spacing::XS;
    pub const PAD: f32 = spacing::M;
    pub const GAP: f32 = spacing::S;
    /// A chip laid open.
    pub const OPEN: Size = Size::new(extent::XL, extent::M);
}

/// The bar over the canvas.
pub mod bar {
    use polaroid_iced::theme::{control, spacing};

    /// How tall the bar is, so the canvas begins at a place that is known.
    pub const HEIGHT: f32 = control::M + 2.0 * spacing::S;
    /// The room of the bytes beside Clear: `99.9 MB`, the longest they read, fills it.
    pub const HELD: f32 = 41.5;
    /// The room of the end of the switch: `Manual 1000s`, the longest it reads, fills it.
    pub const END: f32 = 85.6;
}

/// The roles that the modes glow in on their switch: live, delayed, and by hand.
pub mod mode {
    use polaroid_iced::theme::{Role, Scheme};

    pub fn live(scheme: &Scheme) -> Role {
        scheme.success
    }

    pub fn delay(scheme: &Scheme) -> Role {
        scheme.warning
    }

    pub fn manual(scheme: &Scheme) -> Role {
        scheme.primary
    }
}

/// The size of a card laid open.
pub mod card {
    use iced::Size;
    use polaroid_iced::theme::extent;

    /// An open card until it is resized, and the least that it is resized to: its id, a line of
    /// its form and the head of its table have room in it.
    pub const OPEN: Size = Size::new(extent::XXL, extent::XL);
    pub const LEAST: Size = Size::new(extent::XL, extent::M);
    /// The least that a figure is drawn as wide and as tall as: in less room it is shown smaller.
    pub const FIGURE: Size = Size::new(extent::XL, extent::M);
    /// The parts of a line that its label and its control take, so the controls stand in a column.
    pub const LABEL: u16 = 2;
    pub const CONTROL: u16 = 3;
}
