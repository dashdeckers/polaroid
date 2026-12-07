//! The dots of tags: a small one in the colour of each tag that something carries.

use iced::widget::{container, row, space};
use iced::{Color, Element, Widget};
use polaroid_iced::theme::{self, spacing};
use serde_json::Value;

use super::color;

/// How wide and tall a dot is.
pub const DOT: f32 = 8.0;

/// Returns a dot of `hue`: filled with it, or hollow, a ring of it around nothing.
pub fn dot<'a, Message: 'a>(
    hue: Color,
    is_filled: bool,
) -> Element<'a, Message> {
    container(
        space()
            .width(DOT)
            .height(DOT),
    )
    .style(theme::container::dot(hue, is_filled))
    .boxed()
}

/// Returns a dot for each of the tags `own`, and a hollow one for each that comes `through` a
/// name, in the colours `ui` gives them; none where there is no tag.
pub fn dots<'a, Message: 'a>(
    ui: &Value,
    own: &[&str],
    through: &[&str],
) -> Option<Element<'a, Message>> {
    let filled = own
        .iter()
        .map(|tag| (tag, true));
    let hollow = through
        .iter()
        .map(|tag| (tag, false));
    let dots: Vec<_> = filled
        .chain(hollow)
        .map(|(tag, is_own)| dot(color(ui, tag), is_own))
        .collect();
    (!dots.is_empty()).then(|| {
        row(dots)
            .spacing(spacing::XXS)
            .boxed()
    })
}
