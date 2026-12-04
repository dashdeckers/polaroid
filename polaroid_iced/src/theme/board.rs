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
/// How far, at the least, a wire runs level out of a port before it turns.
pub const BEND: f32 = 40.0;
