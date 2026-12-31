//! The scales everything is sized by: text, spaces, corners, lines, extents and times.

use iced::widget::text::LineHeight;

/// The faces of text: the plots' DejaVu Sans, and its Mono for code and for columns of numbers.
pub mod font {
    use iced::Font;
    use iced::font::Weight;

    pub const SANS: Font = Font::new(zink_fonts::SANS);
    pub const BOLD: Font = SANS.weight(Weight::Bold);
    pub const MONO: Font = Font::new(zink_fonts::MONO);
}

/// How tall a line of text is for its size: one of 13 points stands on a line of 18.
const LEADING: f32 = 18.0 / 13.0;

/// The sizes of text: of fine print, a note beside, what is read and typed, a label, a heading.
/// Each is the size that a line of so many whole pixels is for.
pub mod size {
    use super::LEADING;

    pub const FINE: f32 = 14.0 / LEADING;
    pub const NOTE: f32 = 17.0 / LEADING;
    pub const TEXT: f32 = 18.0 / LEADING;
    pub const TITLE: f32 = 19.0 / LEADING;
    pub const HEADING: f32 = 22.0 / LEADING;
}

/// The height of a line as iced is told it.
pub const LINE_HEIGHT: LineHeight = LineHeight::Relative(LEADING);

/// Returns the height of a line of text of `size`, which is whole for each of the sizes.
pub const fn line(size: f32) -> f32 {
    size * LEADING
}

/// How far a line of text reaches under its baseline, for each point of its size. The faces reach
/// 0.6924 of the size further over the baseline than under it.
pub const DESCENT: f32 = (LEADING - 0.6924) / 2.0;

/// The spaces between and around things, from the least to the most.
pub mod spacing {
    pub const XXS: f32 = 2.0;
    pub const XS: f32 = 4.0;
    pub const S: f32 = 8.0;
    pub const M: f32 = 12.0;
    pub const L: f32 = 16.0;
}

/// How round corners are, from a tick box to a dialog, and a pill.
pub mod radius {
    pub const XXS: f32 = 2.0;
    pub const XS: f32 = 4.0;
    pub const S: f32 = 8.0;
    pub const M: f32 = 12.0;
    /// Half the height of anything, which every renderer rounds it to.
    pub const FULL: f32 = u32::MAX as f32;
}

/// How thick lines are: an outline or a divider, a wire or what is typed in, and a status.
pub mod stroke {
    pub const THIN: f32 = 1.0;
    pub const MEDIUM: f32 = 2.0;
    pub const THICK: f32 = 3.0;
}

/// The side of a control that is pressed: a small one in a column, a button, a large one.
pub mod control {
    use iced::Size;

    /// A sign in a small control, a point under even so that its lines lie on whole pixels.
    pub const SIGN: Size = Size::new(15.0, 11.0);
    /// The six dots of a grip in a line of code, with a point around them.
    pub const GRIP: Size = Size::new(9.0, 11.0);
    pub const S: f32 = 24.0;
    pub const M: f32 = 36.0;
    pub const L: f32 = 40.0;
}

/// How wide or tall what has no size of its own is, from a tile to an open card.
pub mod extent {
    /// The side of a tile, the least of a pane, and a list of tags.
    pub const S: f32 = 140.0;
    /// The height of an open chip, of the least figure and of the least open card; the width of a
    /// column of a table and of a tooltip.
    pub const M: f32 = 200.0;
    pub const L: f32 = 280.0;
    /// A pane beside the cards, and an open card: its height, and the least of its width.
    pub const XL: f32 = 320.0;
    pub const XXL: f32 = 480.0;
}

/// How long things take: a slide, and the rest before a dragged card stacks.
pub mod motion {
    use std::time::Duration;

    pub const SHORT: Duration = Duration::from_millis(200);
    pub const MEDIUM: Duration = Duration::from_millis(400);
}

/// How far a press is dragged before it is a drag.
pub const DRAG: f32 = spacing::XS;
