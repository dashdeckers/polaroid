//! How wide text is when it is drawn.

use iced::advanced::Text;
use iced::advanced::graphics::text::Paragraph;
use iced::advanced::text::{self, Paragraph as _};
use iced::alignment::Vertical;
use iced::{Font, Size};

use crate::theme::LINE_HEIGHT;

/// Returns the width of a line of text of this size in this font.
pub fn width_of(
    content: &str,
    size: f32,
    font: Font,
) -> f32 {
    Paragraph::with_text(Text {
        content,
        bounds: Size::INFINITE,
        size: size.into(),
        line_height: LINE_HEIGHT,
        font,
        align_x: text::Alignment::Default,
        align_y: Vertical::Top,
        shaping: text::Shaping::default(),
        wrapping: text::Wrapping::None,
        ellipsis: text::Ellipsis::None,
        hint_factor: None,
    })
    .min_width()
}
