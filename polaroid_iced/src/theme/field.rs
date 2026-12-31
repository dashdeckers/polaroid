//! The styles of fields and of picks, which are typed in too.

use iced::widget::text_input;
use iced::{Color, Padding, Theme, border};

use super::{Scheme, radius, spacing, stroke};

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
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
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
        // how a value stands is said before what the field is doing
        let (line, width) = match (tone, status) {
            (Tone::Unsaved, _) => (scheme.warning.color, stroke::MEDIUM),
            (Tone::Refused, _) => (scheme.error.color, stroke::MEDIUM),
            (_, text_input::Status::Focused { .. }) => (scheme.primary.color, stroke::MEDIUM),
            (_, text_input::Status::Hovered) => (scheme.outline, stroke::THIN),
            _ => (scheme.outline_variant, stroke::THIN),
        };
        let well = match is_code {
            true => Color::TRANSPARENT,
            false => scheme.surface_container_lowest,
        };
        text_input::Style {
            background: well.into(),
            border: border::rounded(radius::XS)
                .color(line)
                .width(width),
            placeholder: scheme.outline,
            value: match tone {
                Tone::Default => scheme.outline,
                _ => scheme.on_surface,
            },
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
