//! Fields: one to type in and one to pick from, drawn alike, each as its value stands.

use std::sync::atomic::{AtomicU32, Ordering};

use iced::advanced::text::IntoFragment;
use iced::overlay::menu;
use iced::widget::{Button, TextInput, button, container, pick_list, text, text_input};
use iced::{Center, Shadow, Theme, Widget};

use crate::theme::field::{CODE, PAD, Tone, picked, typed};
use crate::theme::{self, font, size, spacing};
use crate::unseen::unseen;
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
    placeholder: impl Into<String>,
    held: Option<T>,
    offered: Vec<T>,
    tone: Tone,
    on_pick: impl Fn(T) -> Message + 'a,
) -> impl Widget<Message> + 'a
where
    T: Clone + PartialEq + ToString + 'a,
    Message: Clone + 'a,
{
    let placeholder = placeholder.into();
    // iced sets the text of a pick in the middle of its height
    let said = held
        .as_ref()
        .map(T::to_string);
    let over = unseen((said, &placeholder, tone));
    let pick = pick_list(held, offered, T::to_string)
        .on_select(on_pick)
        .placeholder(placeholder)
        .padding(PAD)
        .style(picked(tone))
        .menu_style(list);
    container(pick).style(move |_| container::background(over))
}

/// Returns the style of the list that iced opens under a pick, which is drawn anew each time.
fn list(theme: &Theme) -> menu::Style {
    // iced sets the texts of the list so too, and nothing tells how far it is scrolled
    static DRAWN: AtomicU32 = AtomicU32::new(0);
    menu::Style {
        shadow: Shadow {
            color: unseen(DRAWN.fetch_add(1, Ordering::Relaxed)),
            ..Shadow::default()
        },
        ..menu::default(theme)
    }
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
