//! The colour roles of a theme, and the palette iced's own styles read them through.

use iced::theme::palette::{Background, Pair, Palette, Swatch};
use iced::{Color, Theme};

use super::{DARK, LIGHT, opacity, over};

/// A colour and what reads on it, and its quieter container and what reads on that.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Role {
    pub color: Color,
    pub on: Color,
    pub container: Color,
    pub on_container: Color,
}

/// The colour roles of Material Design 3, with two more: for what succeeded, and what warns.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Scheme {
    pub primary: Role,
    pub secondary: Role,
    pub tertiary: Role,
    pub error: Role,
    pub success: Role,
    pub warning: Role,
    /// The window, and what is drawn on it, plainly and more quietly.
    pub surface: Color,
    pub on_surface: Color,
    pub on_surface_variant: Color,
    /// The containers that lie on the window, from the one that stands out least to the most.
    pub surface_container_lowest: Color,
    pub surface_container_low: Color,
    pub surface_container: Color,
    pub surface_container_high: Color,
    pub surface_container_highest: Color,
    /// The line around what is typed in or pressed, and the quieter one that divides.
    pub outline: Color,
    pub outline_variant: Color,
    /// A surface that stands out against all the others, as a tooltip, and what is on it.
    pub inverse_surface: Color,
    pub inverse_on_surface: Color,
    pub shadow: Color,
    pub is_dark: bool,
}

impl Scheme {
    /// Returns the scheme of `theme`: the dark one, or the light.
    pub fn of(theme: &Theme) -> &'static Self {
        match theme
            .palette()
            .is_dark
        {
            true => &DARK,
            false => &LIGHT,
        }
    }

    /// Returns `color` halfway to the window, as the ring of what is found and not yet done.
    pub fn pale(
        &self,
        color: Color,
    ) -> Color {
        over(self.surface, color, opacity::FADED)
    }

    /// Returns the colour `role` glows in: its own on a dark window, its container on a light one.
    pub fn glow(
        &self,
        role: Role,
    ) -> Color {
        match self.is_dark {
            true => role.color,
            false => role.container,
        }
    }

    /// Returns its roles as the palette of iced, which the styles of iced itself are drawn with.
    pub(super) fn palette(&self) -> Palette {
        let pair = |color, text| Pair { color, text };
        let surface = |color| pair(color, self.on_surface);
        let swatch = |role: Role| Swatch {
            base: pair(role.color, role.on),
            weak: pair(role.container, role.on_container),
            strong: pair(over(role.color, role.on, opacity::HOVERED), role.on),
        };
        Palette {
            background: Background {
                base: surface(self.surface),
                weakest: surface(self.surface_container_low),
                weaker: surface(self.surface_container),
                weak: surface(self.surface_container_high),
                neutral: surface(self.surface_container_highest),
                strong: surface(self.outline_variant),
                stronger: surface(over(self.outline_variant, self.outline, opacity::FADED)),
                strongest: surface(self.outline),
            },
            primary: swatch(self.primary),
            // what iced writes quietly in, as a placeholder is
            secondary: Swatch {
                base: pair(self.on_surface_variant, self.surface),
                weak: pair(self.outline, self.surface),
                strong: pair(self.on_surface, self.surface),
            },
            success: swatch(self.success),
            warning: swatch(self.warning),
            danger: swatch(self.error),
            is_dark: self.is_dark,
        }
    }
}
