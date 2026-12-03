//! The measures of a board: how its wheel zooms and pans.

/// How much one step of the wheel zooms, and how far out and in.
pub const ZOOM_STEP: f32 = 1.1;
pub const ZOOM: (f32, f32) = (0.02, 2.5);
/// How far a line of the wheel pans while Ctrl is held, as a page scrolls.
pub const PAGE: f32 = 40.0;
