//! What the window's look knows of a pipeline, which the toolkit's theme does not.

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
}
