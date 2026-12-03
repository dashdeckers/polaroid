//! How colours mix and how far apart they read.

use iced::Color;

/// How much of one colour lies over another, or is left of it.
pub mod opacity {
    /// The colour of its content over what is hovered, and over what is pressed.
    pub const HOVERED: f32 = 0.08;
    pub const PRESSED: f32 = 0.12;
    /// What is left of the content of what cannot be pressed, and of its container.
    pub const DISABLED: f32 = 0.38;
    pub const DISABLED_CONTAINER: f32 = 0.12;
    /// What of a colour tints the paper of what is set apart in it, as an error.
    pub const TINT: f32 = 0.12;
    /// The ink over every other row of a table.
    pub const STRIPE: f32 = 0.04;
    /// What is left of a selection behind its text, and of a line that is only hinted at.
    pub const FAINT: f32 = 0.25;
    /// Halfway: a colour that is dimmed, or mixed evenly with what it lies on.
    pub const FADED: f32 = 0.5;
    /// The paper over what is out of date, and what is left of a colour that glows.
    pub const VEIL: f32 = 0.6;
    /// What is left of what is drawn of a frame that is out of date, as under a veil.
    pub const DIMMED: f32 = 1.0 - VEIL;
}

/// Returns `layer` laid over `base` this opaque, as a state layer is drawn, or a tint.
pub fn over(
    base: Color,
    layer: Color,
    opacity: f32,
) -> Color {
    let alpha = opacity + base.a * (1.0 - opacity);
    if alpha == 0.0 {
        return Color::TRANSPARENT;
    }
    let mix = |under: f32, above: f32| (above * opacity + under * base.a * (1.0 - opacity)) / alpha;
    Color {
        r: mix(base.r, layer.r),
        g: mix(base.g, layer.g),
        b: mix(base.b, layer.b),
        a: alpha,
    }
}

/// Returns how far apart two colours are to the eye, as WCAG measures it: from 1 to 21.
pub fn contrast(
    one: Color,
    other: Color,
) -> f32 {
    let (one, other) = (
        one.relative_luminance() + 0.05,
        other.relative_luminance() + 0.05,
    );
    one.max(other) / one.min(other)
}
