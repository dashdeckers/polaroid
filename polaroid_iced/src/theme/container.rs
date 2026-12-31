//! The styles of what holds other things.

use iced::widget::container::Style;
use iced::{Color, Theme, border};

use super::elevation::outlined;
use super::{Elevation, Scheme, opacity, radius, stroke};

/// Returns the style of what lies a little over the window, its corners rounded by `radius`:
/// outlined, and with a shadow.
pub fn raised(radius: f32) -> impl Fn(&Theme) -> Style {
    move |theme| {
        let scheme = Scheme::of(theme);
        Style::default()
            .background(Elevation::Raised.surface(scheme))
            .border(outlined(scheme, radius))
            .shadow(Elevation::Raised.shadow(scheme))
    }
}

/// Returns the style of a card, which lies a little over the window.
pub fn card(theme: &Theme) -> Style {
    raised(radius::M)(theme)
}

/// Returns the style of a part of a card that shows what it is, as its plate: an outlined well.
pub fn section(theme: &Theme) -> Style {
    let scheme = Scheme::of(theme);
    Style::default()
        .background(scheme.surface_container_lowest)
        .border(outlined(scheme, radius::S))
}

/// Returns the style of a veil over a well, under which what the well shows is pale.
pub fn veil(theme: &Theme) -> Style {
    let well = Scheme::of(theme).surface_container_lowest;
    Style::default()
        .background(well.scale_alpha(opacity::VEIL))
        .border(border::rounded(radius::S))
}

/// Returns the style of a pane beside the cards: a step off the window's ground, and no border.
pub fn sheet(theme: &Theme) -> Style {
    Style::default().background(Scheme::of(theme).surface_container_low)
}

/// Returns the style of what lies over a slot: an outline while it `is_lit`, as what is carried
/// may be let go on it, and a veil of its colour while it `is_taking` the drop. Else it is
/// outlined as an error where what it holds `is_wrong`.
pub fn slot(
    is_lit: bool,
    is_taking: bool,
    is_wrong: bool,
) -> impl Fn(&Theme) -> Style {
    move |theme| {
        let scheme = Scheme::of(theme);
        let filled = scheme
            .primary
            .color
            .scale_alpha(0.2);
        match (is_lit, is_taking) {
            (false, _) if is_wrong => ringed(scheme.error.color),
            (false, _) => Style::default(),
            (true, false) => lit(theme),
            (true, true) => lit(theme).background(filled),
        }
    }
}

/// Returns the style of a line that what is dragged would take the place of: outlined in colour.
pub fn lit(theme: &Theme) -> Style {
    ringed(
        Scheme::of(theme)
            .primary
            .color,
    )
}

/// Returns the style of what has a thin outline of `color` and nothing else.
fn ringed(color: Color) -> Style {
    let outline = border::rounded(radius::S)
        .color(color)
        .width(stroke::THIN);
    Style::default().border(outline)
}

/// Returns the style of a dot of `hue`: filled with it, or a ring of it around nothing.
pub fn dot(
    hue: Color,
    is_filled: bool,
) -> impl Fn(&Theme) -> Style {
    move |_| {
        let ring = border::rounded(radius::FULL)
            .color(hue)
            .width(stroke::MEDIUM);
        match is_filled {
            true => Style::default()
                .background(hue)
                .border(border::rounded(radius::FULL)),
            false => Style::default().border(ring),
        }
    }
}

/// Returns the style of what is said of a thing under the cursor, which stands out over all.
pub fn tooltip(theme: &Theme) -> Style {
    let scheme = Scheme::of(theme);
    Style::default()
        .background(scheme.inverse_surface)
        .color(scheme.inverse_on_surface)
        .border(border::rounded(radius::XS))
        .shadow(Elevation::Floating.shadow(scheme))
}
