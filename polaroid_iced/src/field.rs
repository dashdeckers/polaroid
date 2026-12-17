//! Fields: one to type in and one to pick from, drawn alike, each as its value stands.

use std::fmt::Display;

use iced::advanced::text::IntoFragment;
use iced::widget::pick_list::Handle;
use iced::widget::text::Ellipsis;
use iced::widget::{Button, TextInput, button, combo_box, pick_list, text, text_input};
use iced::{Center, Widget};

use crate::roomy::roomy;
use crate::theme::field::{CODE, PAD, Tone, narrowed, picked, typed};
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
        .style(picked(tone, false))
}

/// How wide the bar is that iced lays over the right of a menu too long for its window.
const BAR: f32 = 10.0;

/// Returns how wide a pick is that shows `shown` as code.
fn fit(shown: &str) -> f32 {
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

/// Returns a pick of code as wide as what it shows and without an arrow, so that the line it
/// stands on reads as it is written. Its menu is as wide as the longest of what it offers, and
/// the bar it is scrolled by.
pub fn fitted_pick<'a, T, Message>(
    placeholder: &'a str,
    held: Option<T>,
    offered: Vec<T>,
    on_pick: impl Fn(T) -> Message + 'a,
) -> impl Widget<Message> + 'a
where
    T: Clone + PartialEq + ToString + 'a,
    Message: Clone + 'a,
{
    let shown = held
        .as_ref()
        .map_or(placeholder.to_owned(), T::to_string);
    // code is set in a face of one width, so the longest of what is offered is the widest
    let longest = offered
        .iter()
        .map(T::to_string)
        .max_by_key(|offered| {
            offered
                .chars()
                .count()
        });
    let pick = pick_list(held, offered, T::to_string)
        .on_select(on_pick)
        .placeholder(placeholder)
        .padding(CODE)
        .font(font::MONO)
        .text_size(size::TEXT)
        .handle(Handle::None)
        // as wide as what it shows, which a zoom that rounds it a hair wider must not cut
        .width(fit(&shown))
        .ellipsis(Ellipsis::None)
        .style(picked(Tone::Given, true));
    roomy(pick, fit(&longest.unwrap_or_default()) + BAR)
}

/// Returns a pick of code that is typed in, and offers those of `offered` that have every word
/// typed. It holds `held`, which reads quietly while another is typed in its place, or shows
/// `placeholder`, and is as wide as that; while `typed` is typed in it, it has room for the
/// longer of the two and for the caret. Its menu is as wide as a pick's. It tells what is typed
/// in it, and none once it is left with nothing picked.
pub fn typed_pick<'a, T, Message>(
    offered: &'a combo_box::State<T>,
    placeholder: &str,
    held: Option<&T>,
    typed: Option<&str>,
    on_typed: impl Fn(Option<String>) -> Message + 'a,
    on_pick: impl Fn(T) -> Message + 'a,
) -> impl Widget<Message> + 'a
where
    T: Display + Clone + 'static,
    Message: Clone + 'a,
{
    let shown = held.map_or_else(|| placeholder.to_owned(), T::to_string);
    let width = fit(&shown);
    let width = typed.map_or(width, |typed| width.max(fit(typed)) + spacing::XS);
    let longest = offered
        .options()
        .iter()
        .map(T::to_string)
        .max_by_key(|offered| {
            offered
                .chars()
                .count()
        });
    let pick = combo_box(offered, shown, held, on_pick)
        .on_close(on_typed(None))
        .on_input(move |typed| on_typed(Some(typed)))
        .padding(CODE)
        .font(font::MONO)
        .size(size::TEXT)
        .width(width)
        .ellipsis(Ellipsis::None)
        .input_style(narrowed);
    roomy(pick, fit(&longest.unwrap_or_default()) + BAR)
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
