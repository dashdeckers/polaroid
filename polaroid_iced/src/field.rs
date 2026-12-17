//! Fields: one to type in and one to pick from, drawn alike, each as its value stands.

use iced::advanced::text::IntoFragment;
use iced::widget::{Button, TextInput, button, pick_list, text, text_input};
use iced::{Center, Widget};

use crate::theme::field::{CODE, PAD, Tone, picked, typed};
use crate::theme::{self, font, size, spacing};
use crate::width_of;

/// Returns a field to type in that holds `value`, or shows `placeholder` while it is empty.
pub fn field<'a, Message: Clone + 'a>(
    placeholder: &'a str,
    value: impl IntoFragment<'a>,
    tone: Tone,
) -> TextInput<'a, Message> {
    text_input(placeholder, value)
        .padding(PAD)
        .style(typed(tone, false))
}

/// Returns a list that holds `held` of what is `offered`, or shows `placeholder`, and tells a pick.
pub fn pick<'a, T, Message>(
    placeholder: &'a str,
    held: Option<T>,
    offered: Vec<T>,
    tone: Tone,
    on_pick: impl Fn(T) -> Message + 'a,
) -> impl Widget<Message> + 'a
where
    T: Clone + PartialEq + ToString + 'a,
    Message: Clone + 'a,
{
    pick_list(held, offered, T::to_string)
        .on_select(on_pick)
        .placeholder(placeholder)
        .padding(PAD)
        .style(picked(tone))
}

/// Returns how wide a pick is that shows `shown` as code.
pub(crate) fn fit(shown: &str) -> f32 {
    width_of(shown, size::TEXT, font::MONO) + CODE.x()
}

/// Returns a field of code as wide as what it shows: `value`, or `placeholder` while it is empty.
pub fn fitted<'a, Message: Clone + 'a>(
    placeholder: &'a str,
    value: &str,
    tone: Tone,
) -> TextInput<'a, Message> {
    let shown = [value, placeholder][usize::from(value.is_empty())];
    field(placeholder, value.to_owned(), tone)
        .padding(CODE)
        .style(typed(tone, true))
        .font(font::MONO)
        .size(size::TEXT)
        // with room for the caret, half of it on either side of what is shown
        .width(fit(shown) + spacing::XS)
        .align_x(Center)
}

/// Returns a word of code that a press turns into another, as `True` into `False`: it has the
/// room of a pick of code about it, and no well.
pub fn word<'a, Message: Clone + 'a>(shown: &'a str) -> Button<'a, Message> {
    let shown = text(shown)
        .font(font::MONO)
        .size(size::TEXT);
    button(shown.boxed())
        .padding(CODE)
        .style(theme::button::word)
}
