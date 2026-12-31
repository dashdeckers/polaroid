//! The look of polaroid in one place: its colours, its text, its scales and its styles.
//!
//! The roles, surfaces and state layers are those of Material Design 3, as iced_md3
//! (github.com/ColdMaterial/iced_md3, MIT, © 2026 tpaau) brings them to iced.

mod baseline;
pub mod board;
pub mod button;
mod color;
pub mod container;
mod elevation;
pub mod field;
pub mod menu;
mod scale;
mod scheme;
pub mod table;
pub mod text;

use std::borrow::Cow;

pub use baseline::{DARK, LIGHT};
pub use color::{contrast, opacity, over};
pub use elevation::{Elevation, halo};
use iced::theme::palette::Seed;
use iced::{Settings, Theme};
pub use scale::{
    DESCENT,
    DRAG,
    LINE_HEIGHT,
    control,
    extent,
    font,
    line,
    motion,
    radius,
    size,
    spacing,
    stroke,
};
pub use scheme::{Role, Scheme};

/// Returns the theme of a window while the system is light.
pub fn light() -> Theme {
    themed("Polaroid Light", &LIGHT)
}

/// Returns the theme of a window while the system is dark.
pub fn dark() -> Theme {
    themed("Polaroid Dark", &DARK)
}

/// Returns a theme of `scheme`, so that iced's own styles are drawn in its roles too.
fn themed(
    name: &'static str,
    scheme: &'static Scheme,
) -> Theme {
    let seed = Seed {
        background: scheme.surface,
        text: scheme.on_surface,
        primary: scheme.primary.color,
        success: scheme.success.color,
        warning: scheme.warning.color,
        danger: scheme.error.color,
    };
    Theme::custom_with_fn(name, seed, |_| scheme.palette())
}

/// Returns what a window and a simulator of it run with: the faces loaded and how text is set.
pub fn settings() -> Settings {
    Settings {
        fonts: zink_fonts::ALL
            .iter()
            .map(|font| Cow::Borrowed(font.data()))
            .collect(),
        font: font::SANS,
        text_size: size::TEXT.into(),
        line_height: LINE_HEIGHT,
        ..Settings::default()
    }
}
