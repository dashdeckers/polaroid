//! The measures of a board: how its wheel zooms and pans.

/// How much one step of the wheel zooms, and how far out and in.
pub const ZOOM_STEP: f32 = 1.1;
pub const ZOOM: (f32, f32) = (0.02, 2.5);
/// How far a line of the wheel pans while Ctrl is held, as a page scrolls.
pub const PAGE: f32 = 40.0;
/// The room left around all the cards when a board shows them all.
pub const MARGIN: f32 = 40.0;
/// Half the width of a port on a card's edge; a press twice as far from its middle is on it.
pub const PORT: f32 = 5.0;
/// How wide a port and a grip are to a press on the screen at the least, however far out.
pub const TARGET: f32 = 12.0;
/// How far, at the least, a wire runs level out of a port before it turns.
pub const BEND: f32 = 40.0;
/// The side of the corner of a card that resizes it, and the radius of each dot drawn there.
pub const GRIP: f32 = 14.0;
pub const SPECK: f32 = 1.5;
/// How wide the ring on a card's edge is among the cards, and on the screen at the least.
pub const RING: (f32, f32) = (super::stroke::THICK, super::stroke::MEDIUM);
/// How far the halo of a card reaches among the cards, and on the screen at the least.
pub const HALO: (f32, f32) = (super::spacing::L, super::spacing::S);
/// How much of the smaller of two cards lies on the other for the one dragged to stack with it.
pub const OVERLAP: f32 = super::opacity::FADED;

/// How far around a card each ring of a mark lies from the one within it.
pub const MARK: f32 = 5.0;
