//! The styles of text.

use iced::widget::text::Style;
use iced::{Color, Theme};

use super::Scheme;

/// Returns the style of text said quietly, beside what matters.
pub fn muted(theme: &Theme) -> Style {
    of(Scheme::of(theme).on_surface_variant)
}

/// Returns the style of text that says what is wrong.
pub fn error(theme: &Theme) -> Style {
    let scheme = Scheme::of(theme);
    of(scheme.error.color)
}

/// Returns the style of text of this colour.
fn of(color: Color) -> Style {
    Style {
        color: Some(color),
        ..Style::default()
    }
}
