//! The measures and the look of a menu: its lists, their lines, and the line that is lit.

use iced::{Border, Color, Shadow, Theme, border};

use super::elevation::outlined;
use super::{Elevation, Scheme, line, radius, size, spacing};

/// The size of its text, the height of a line, and the room left and right of what a line reads.
pub const TEXT: f32 = size::TEXT;
pub const LINE: f32 = line(TEXT) + spacing::S;
pub const SIDE: f32 = spacing::M;
/// The room above the first line of a list and below its last, and around the mark of a lit line.
pub const EDGE: f32 = spacing::XS;
/// The room between what a line reads and what is said at its end.
pub const GAP: f32 = spacing::L;
/// The side of the arrow that marks a group as one that opens, and the room the arrow takes.
pub const ARROW: f32 = spacing::S;
pub const MARK: f32 = ARROW + spacing::S;

/// What a list of a menu is drawn with.
#[derive(Clone, Copy, Debug)]
pub struct Style {
    pub background: Color,
    pub border: Border,
    pub shadow: Shadow,
    pub text: Color,
    /// What is said at the end of a line, as its shortcut.
    pub aside: Color,
    /// The mark under the line that is lit, how round it is, and what is written on it.
    pub lit: Color,
    pub mark: Border,
    pub on_lit: Color,
}

/// Returns what a list of a menu is drawn with: it floats, and a line is lit in the secondary
/// container.
pub fn list(theme: &Theme) -> Style {
    let scheme = Scheme::of(theme);
    Style {
        background: Elevation::Floating.surface(scheme),
        border: outlined(scheme, radius::S),
        shadow: Elevation::Floating.shadow(scheme),
        text: scheme.on_surface,
        aside: scheme.on_surface_variant,
        lit: scheme
            .secondary
            .container,
        mark: border::rounded(radius::XS),
        on_lit: scheme
            .secondary
            .on_container,
    }
}
