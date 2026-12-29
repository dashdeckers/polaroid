//! The dots of tags: a small one in the colour of each tag, beside what carries it or in a line
//! that ticks it.

use iced::mouse::Interaction;
use iced::widget::text::{Ellipsis, IntoFragment};
use iced::widget::{checkbox, container, mouse_area, row, space};
use iced::{Center, Color, Element, Widget};
use polaroid_iced::theme::{self, size, spacing};
use serde_json::Value;

use super::color;
use crate::card;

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

/// Returns a line to tick, which tells `told` wherever on it a press is: its box, its dot of
/// `hue`, and its name, cut at its end.
pub fn tick<'a, Message: Clone + 'a>(
    is_on: bool,
    hue: Color,
    name: impl IntoFragment<'a>,
    told: Message,
) -> Element<'a, Message> {
    let toggled = told.clone();
    let name = card::line(name)
        .size(size::TEXT)
        .ellipsis(Ellipsis::End);
    let line = row![
        checkbox(is_on).on_toggle(move |_| toggled.clone()),
        dot(hue, true),
        name
    ]
    .spacing(spacing::XS)
    .align_y(Center);
    mouse_area(line)
        .on_press(told)
        .interaction(Interaction::Pointer)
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
