//! The baseline schemes of Material Design 3, light and dark.

use iced::Color;

use super::{Role, Scheme};

/// Returns a colour of six hexadecimal digits, as a constant.
const fn hex(rgb: u32) -> Color {
    Color::from_packed_rgb8(rgb)
}

/// The baseline scheme of Material Design 3 on a light system.
pub const LIGHT: Scheme = Scheme {
    primary: Role {
        color: hex(0x6750A4),
        on: hex(0xFFFFFF),
        container: hex(0xEADDFF),
        on_container: hex(0x4F378B),
    },
    secondary: Role {
        color: hex(0x625B71),
        on: hex(0xFFFFFF),
        container: hex(0xE8DEF8),
        on_container: hex(0x4A4458),
    },
    tertiary: Role {
        color: hex(0x7D5260),
        on: hex(0xFFFFFF),
        container: hex(0xFFD8E4),
        on_container: hex(0x633B48),
    },
    error: Role {
        color: hex(0xB3261E),
        on: hex(0xFFFFFF),
        container: hex(0xF9DEDC),
        on_container: hex(0x8C1D18),
    },
    success: Role {
        color: hex(0x386A20),
        on: hex(0xFFFFFF),
        container: hex(0xB8F397),
        on_container: hex(0x205107),
    },
    warning: Role {
        color: hex(0x7C5800),
        on: hex(0xFFFFFF),
        container: hex(0xFFDEA6),
        on_container: hex(0x5E4200),
    },
    surface: hex(0xFEF7FF),
    on_surface: hex(0x1D1B20),
    on_surface_variant: hex(0x49454F),
    surface_container_lowest: hex(0xFFFFFF),
    surface_container_low: hex(0xF7F2FA),
    surface_container: hex(0xF3EDF7),
    surface_container_high: hex(0xECE6F0),
    surface_container_highest: hex(0xE6E0E9),
    outline: hex(0x79747E),
    outline_variant: hex(0xCAC4D0),
    inverse_surface: hex(0x322F35),
    inverse_on_surface: hex(0xF5EFF7),
    shadow: hex(0x000000),
    is_dark: false,
};

/// The baseline scheme of Material Design 3 on a dark system.
pub const DARK: Scheme = Scheme {
    primary: Role {
        color: hex(0xD0BCFF),
        on: hex(0x381E72),
        container: hex(0x4F378B),
        on_container: hex(0xEADDFF),
    },
    secondary: Role {
        color: hex(0xCCC2DC),
        on: hex(0x332D41),
        container: hex(0x4A4458),
        on_container: hex(0xE8DEF8),
    },
    tertiary: Role {
        color: hex(0xEFB8C8),
        on: hex(0x492532),
        container: hex(0x633B48),
        on_container: hex(0xFFD8E4),
    },
    error: Role {
        color: hex(0xF2B8B5),
        on: hex(0x601410),
        container: hex(0x8C1D18),
        on_container: hex(0xF9DEDC),
    },
    success: Role {
        color: hex(0x9CD67D),
        on: hex(0x0C3900),
        container: hex(0x205107),
        on_container: hex(0xB8F397),
    },
    warning: Role {
        color: hex(0xF8BD49),
        on: hex(0x422C00),
        container: hex(0x5E4200),
        on_container: hex(0xFFDEA6),
    },
    surface: hex(0x141218),
    on_surface: hex(0xE6E0E9),
    on_surface_variant: hex(0xCAC4D0),
    surface_container_lowest: hex(0x0F0D13),
    surface_container_low: hex(0x1D1B20),
    surface_container: hex(0x211F26),
    surface_container_high: hex(0x2B2930),
    surface_container_highest: hex(0x36343B),
    outline: hex(0x938F99),
    outline_variant: hex(0x49454F),
    inverse_surface: hex(0xE6E0E9),
    inverse_on_surface: hex(0x322F35),
    shadow: hex(0x000000),
    is_dark: true,
};
