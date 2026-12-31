//! The styles of buttons.

use iced::widget::button::{Status, Style};
use iced::{Color, Theme, border};

use super::{Scheme, opacity, over, radius, stroke};

/// Returns the style of a button of what is on, filled with the primary colour.
pub fn filled(
    theme: &Theme,
    status: Status,
) -> Style {
    let primary = Scheme::of(theme).primary;
    styled(theme, primary.color, primary.on, status)
}

/// Returns the style of a button beside the one that matters most, in the secondary container.
pub fn tonal(
    theme: &Theme,
    status: Status,
) -> Style {
    let secondary = Scheme::of(theme).secondary;
    styled(theme, secondary.container, secondary.on_container, status)
}

/// Returns the style of a toggle: filled while it is on, and tonal while it is off.
pub fn selected(is_on: bool) -> fn(&Theme, Status) -> Style {
    match is_on {
        true => filled,
        false => tonal,
    }
}

/// Where a button lies in a pill of buttons: at its round start or end, or between them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Segment {
    First,
    Inner,
    Last,
}

/// Returns `style` for a button at `at` in a pill of buttons: barely round where two meet.
pub fn segment(
    style: fn(&Theme, Status) -> Style,
    at: Segment,
) -> impl Fn(&Theme, Status) -> Style {
    let (left, right) = match at {
        Segment::First => (radius::FULL, radius::XS),
        Segment::Inner => (radius::XS, radius::XS),
        Segment::Last => (radius::XS, radius::FULL),
    };
    move |theme, status| {
        let style = style(theme, status);
        Style {
            border: style
                .border
                .rounded(border::Radius {
                    top_left: left,
                    bottom_left: left,
                    top_right: right,
                    bottom_right: right,
                }),
            ..style
        }
    }
}

/// Returns the style of a button that is a sign, in the quieter colour of what is on a surface.
pub fn icon(
    theme: &Theme,
    status: Status,
) -> Style {
    styled(
        theme,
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
    styled(theme, Color::TRANSPARENT, scheme.error.color, status)
}

/// Returns the style of a word of code that a press turns: in the primary colour, and outlined
/// only under the cursor, as a pick of code is.
pub fn word(
    theme: &Theme,
    status: Status,
) -> Style {
    let scheme = Scheme::of(theme);
    let line = match status {
        Status::Hovered | Status::Pressed => scheme.outline,
        Status::Active | Status::Disabled => Color::TRANSPARENT,
    };
    Style {
        text_color: scheme.primary.color,
        border: border::rounded(radius::XS)
            .color(line)
            .width(stroke::THIN),
        ..Style::default()
    }
}

/// Returns a pill of `container` with `content` on it, which lies over it while hovered or pressed.
/// One that takes no press is quiet, and alike whatever the two are.
fn styled(
    theme: &Theme,
    container: Color,
    content: Color,
    status: Status,
) -> Style {
    let scheme = Scheme::of(theme);
    let quiet = scheme.surface_container_high;
    let (ground, ink) = match status {
        Status::Active => (container, content),
        Status::Hovered => (over(container, content, opacity::HOVERED), content),
        Status::Pressed => (over(container, content, opacity::PRESSED), content),
        // a sign has no ground here either
        Status::Disabled => (quiet.scale_alpha(container.a), scheme.outline),
    };
    Style {
        background: Some(ground.into()),
        text_color: ink,
        border: border::rounded(radius::FULL),
        ..Style::default()
    }
}
