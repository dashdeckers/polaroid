//! How a line of text is set, and how wide it is when it is drawn.

use iced::advanced::Text;
use iced::advanced::graphics::text::Paragraph;
use iced::advanced::text::{self, Paragraph as _};
use iced::alignment::Vertical;
use iced::{Font, Size};

use crate::theme::LINE_HEIGHT;

/// Returns `content` as the toolkit sets a line of text in `bounds`: on one line, whole, about the
/// middle of the height it is drawn at.
pub(crate) fn set<Content>(
    content: Content,
    size: f32,
    font: Font,
    bounds: Size,
) -> Text<Content> {
    Text {
        content,
        bounds,
        size: size.into(),
        line_height: LINE_HEIGHT,
        font,
        align_x: text::Alignment::Default,
        align_y: Vertical::Center,
        shaping: text::Shaping::default(),
        wrapping: text::Wrapping::None,
        ellipsis: text::Ellipsis::None,
        hint_factor: None,
    }
}

/// Returns the width of a line of text of this size in this font.
pub fn width_of(
    content: &str,
    size: f32,
    font: Font,
) -> f32 {
    Paragraph::with_text(set(content, size, font, Size::INFINITE)).min_width()
}
