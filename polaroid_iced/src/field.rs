//! Fields: one to type in and one to pick from, drawn alike, each as its value stands.

use iced::Widget;
use iced::advanced::text::IntoFragment;
use iced::widget::{TextInput, pick_list, text_input};

use crate::theme::field::{PAD, Tone, picked, typed};

/// Returns a field to type in that holds `value`, or shows `placeholder` while it is empty.
pub fn field<'a, Message: Clone + 'a>(
    placeholder: &'a str,
    value: impl IntoFragment<'a>,
    tone: Tone,
) -> TextInput<'a, Message> {
    text_input(placeholder, value)
        .padding(PAD)
        .style(typed(tone))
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
