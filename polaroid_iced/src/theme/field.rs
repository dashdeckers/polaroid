//! The styles of fields: what is typed in, and what opens a list to pick from.

use iced::widget::{pick_list, text_input};
use iced::{Border, Color, Padding, Theme, border};

use super::{Scheme, opacity, radius, spacing, stroke};

/// The room around what a field holds.
pub const PAD: Padding = Padding {
    top: spacing::XS,
    right: spacing::S,
    bottom: spacing::XS,
    left: spacing::S,
};

/// The room around what a field of code holds: little, so that its line reads as it is written.
pub const CODE: Padding = Padding::new(spacing::XXS);

/// How a value stands, which the field that holds it shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tone {
    Given,
    /// It is the default, and written quietly.
    Default,
    /// It is typed and not yet taken, and outlined as a warning.
    Unsaved,
    /// There is none where there has to be one, or it is refused: outlined as an error.
    Refused,
}

/// Returns the style of a field to type in whose value stands as `tone`; one of code has no
/// well, so that what it lies on shows through it.
pub fn typed(
    tone: Tone,
    is_code: bool,
) -> impl Fn(&Theme, text_input::Status) -> text_input::Style {
    move |theme, status| {
        let scheme = Scheme::of(theme);
        let is_used = matches!(status, text_input::Status::Focused { .. });
        let is_hovered = status == text_input::Status::Hovered;
        let is_disabled = status == text_input::Status::Disabled;
        let (well, border, value) = field(scheme, tone, (is_used, is_hovered, is_disabled));
        let well = [well, Color::TRANSPARENT][usize::from(is_code)];
        text_input::Style {
            background: well.into(),
            border,
            placeholder: scheme.outline,
            value,
            selection: scheme
                .primary
                .container,
        }
    }
}

/// Returns the style of a pick of code that is typed in: a field of code that reads as it is
/// written until the cursor is on it or it is typed in.
pub fn narrowed(
    theme: &Theme,
    status: text_input::Status,
) -> text_input::Style {
    let style = typed(Tone::Given, true)(theme, status);
    let border = match status {
        text_input::Status::Active => style
            .border
            .color(Color::TRANSPARENT),
        _ => style.border,
    };
    text_input::Style { border, ..style }
}

/// Returns the style of a list to pick from whose pick stands as `tone`, drawn as a field is.
pub fn picked(
    tone: Tone,
    is_code: bool,
) -> impl Fn(&Theme, pick_list::Status) -> pick_list::Style {
    move |theme, status| {
        let scheme = Scheme::of(theme);
        let is_used = matches!(status, pick_list::Status::Opened { .. });
        let is_hovered = status == pick_list::Status::Hovered;
        let is_disabled = status == pick_list::Status::Disabled;
        let (well, border, text_color) = field(scheme, tone, (is_used, is_hovered, is_disabled));
        let well = [well, Color::TRANSPARENT][usize::from(is_code)];
        // a pick of code reads as it is written until the cursor is on it
        let border = match is_code && !is_used && !is_hovered {
            true => border.color(Color::TRANSPARENT),
            false => border,
        };
        pick_list::Style {
            text_color,
            placeholder_color: scheme.outline,
            handle_color: scheme.on_surface_variant,
            background: well.into(),
            border,
        }
    }
}

/// Returns the well of a field, its outline and the colour of what is written in it.
fn field(
    scheme: &Scheme,
    tone: Tone,
    (is_used, is_hovered, is_disabled): (bool, bool, bool),
) -> (Color, Border, Color) {
    // how a value stands is said before what the field is doing
    let (line, width) = match tone {
        Tone::Unsaved => (scheme.warning.color, stroke::MEDIUM),
        Tone::Refused => (scheme.error.color, stroke::MEDIUM),
        _ if is_used => (scheme.primary.color, stroke::MEDIUM),
        _ if is_hovered => (scheme.outline, stroke::THIN),
        _ => (scheme.outline_variant, stroke::THIN),
    };
    let written = match (is_disabled, tone) {
        (true, _) => scheme
            .on_surface
            .scale_alpha(opacity::DISABLED),
        (false, Tone::Default) => scheme.outline,
        (false, _) => scheme.on_surface,
    };
    let outline = border::rounded(radius::XS)
        .color(line)
        .width(width);
    (scheme.surface_container_lowest, outline, written)
}
