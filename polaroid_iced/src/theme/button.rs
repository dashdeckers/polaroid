//! The styles of buttons.

use iced::widget::button::{Status, Style};
use iced::{Color, Theme, border};

use super::{Scheme, opacity, over, radius};

/// Returns the style of a button of what is on, filled with the primary colour.
pub fn filled(
    theme: &Theme,
    status: Status,
) -> Style {
    let primary = Scheme::of(theme).primary;
    styled(primary.color, primary.on, status)
}

/// Returns the style of a button that is a sign, in the quieter colour of what is on a surface.
pub fn icon(
    theme: &Theme,
    status: Status,
) -> Style {
    styled(
        Color::TRANSPARENT,
        Scheme::of(theme).on_surface_variant,
        status,
    )
}

/// Returns the style of a sign that deletes, in the colour of an error.
pub fn danger(
    theme: &Theme,
    status: Status,
) -> Style {
    let scheme = Scheme::of(theme);
    styled(Color::TRANSPARENT, scheme.error.color, status)
}

/// Returns a pill of `container` with `content` on it, which lies over it while hovered or pressed.
fn styled(
    container: Color,
    content: Color,
    status: Status,
) -> Style {
    let layer = match status {
        Status::Hovered => opacity::HOVERED,
        Status::Pressed => opacity::PRESSED,
        Status::Active | Status::Disabled => 0.0,
    };
    // a button that takes no press is drawn faded
    let fade = match status {
        Status::Disabled => opacity::DISABLED,
        _ => 1.0,
    };
    Style {
        background: Some(
            over(container, content, layer)
                .scale_alpha(fade)
                .into(),
        ),
        text_color: content.scale_alpha(fade),
        border: border::rounded(radius::FULL),
        ..Style::default()
    }
}
