//! How high a surface lies over the window, its glow, and the line around one that is set apart.

use iced::{Border, Color, Shadow, Vector, border};

use super::{Scheme, opacity, spacing, stroke};

/// How high a surface lies over the window: the container it is filled with, and its shadow.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Elevation {
    /// Just over the window, as a card.
    Raised,
    /// Over all else, as a menu.
    Floating,
}

impl Elevation {
    /// Returns the container it is filled with.
    pub fn surface(
        self,
        scheme: &Scheme,
    ) -> Color {
        match self {
            Self::Raised => scheme.surface_container_low,
            Self::Floating => scheme.surface_container,
        }
    }

    /// Returns the shadow it casts, one where Material Design has two, after iced_md3.
    pub fn shadow(
        self,
        scheme: &Scheme,
    ) -> Shadow {
        let (down, blur, alpha) = match self {
            Self::Raised => (1.0, 3.0, 0.15),
            Self::Floating => (2.0, 6.0, 0.18),
        };
        Shadow {
            color: scheme
                .shadow
                .scale_alpha(alpha),
            offset: Vector::new(0.0, down),
            blur_radius: blur,
        }
    }
}

/// Returns a glow of `color` around what is lit: a shadow that falls nowhere.
pub fn halo(color: Color) -> Shadow {
    Shadow {
        color: color.scale_alpha(opacity::VEIL),
        offset: Vector::ZERO,
        blur_radius: spacing::S,
    }
}

/// Returns the line around a surface that is set apart, as round as `radius`.
pub(super) fn outlined(
    scheme: &Scheme,
    radius: f32,
) -> Border {
    border::rounded(radius)
        .color(scheme.outline_variant)
        .width(stroke::THIN)
}
