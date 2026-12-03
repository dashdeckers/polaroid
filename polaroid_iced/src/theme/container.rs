//! The styles of what holds other things.

use iced::Theme;
use iced::widget::container::Style;

use super::elevation::outlined;
use super::{Elevation, Scheme, radius};

/// Returns the style of a card, a little over the window: rounded, outlined, and with a shadow.
pub fn card(theme: &Theme) -> Style {
    let scheme = Scheme::of(theme);
    Style::default()
        .background(Elevation::Raised.surface(scheme))
        .border(outlined(scheme, radius::M))
        .shadow(Elevation::Raised.shadow(scheme))
}
