//! What a slot holds beside what its control draws: the pill of a name, and what is typed where
//! anything may stand, with what it was read as.

use iced::Element;
use iced::widget::{button, text};
use polaroid_core::names::{Kind, Reference};
use polaroid_edit::{Edit, Place};
use polaroid_form::{Number, any};
use polaroid_iced::theme::field::Tone;
use polaroid_iced::theme::{self, size, spacing};
use polaroid_iced::{fitted, told};
use serde_json::Value;

use super::{Looks, said, token, typed_as};
use crate::card::Message;

/// Returns a field of code that shows `written`, or `placeholder` while it is empty, and puts what
/// `read` makes of what is typed in it at `place`, as `typed_as` has it.
pub fn typed<'a>(
    placeholder: &'a str,
    written: &str,
    place: &Place,
    looks: Looks<'a>,
    read: fn(&str) -> Value,
) -> Element<'a, Message> {
    let code = |shown: &str, tone| fitted(placeholder, shown, tone);
    let read = move |text: &str| Some(read(text));
    typed_as(
        code,
        written,
        Tone::Given,
        place.clone(),
        looks,
        read,
        &Number::default(),
    )
}

/// Returns the tag after a field where anything may stand: what `given`, at `place`, was read
/// as, and at a press the next thing its characters spell in its place.
pub fn tag<'a>(
    given: &Value,
    place: &Place,
    looks: Looks<'a>,
) -> Option<Element<'a, Message>> {
    let turn = any::turned(given).map(|next| Edit::Put(place.clone(), Some(next)));
    let tag = button(text(any::kind(given)?).size(size::FINE))
        .padding([0.0, spacing::XXS])
        .style(theme::button::icon)
        .on_press_maybe(turn.map(Message::Edit));
    Some(looks.help.of(
        tag,
        "What this was read as. Press to read its characters as the next thing they spell: \
         a whole number, a float, text.",
    ))
}

/// Returns the name `named` that the slot at `place` holds: its pill, which says what it names
/// while the cursor rests on it and tells of a double press.
pub fn named<'a>(
    named: Reference<'a>,
    place: &Place,
    kind: Kind,
    looks: Looks<'a>,
) -> Element<'a, Message> {
    let body = looks
        .document
        .expressions
        .get(named.name);
    let value = looks
        .document
        .values
        .get(named.name)
        .and_then(|value| value.pointer(named.at));
    let says = body
        .or(value)
        .map(|names| said(names, body.is_some(), looks));
    let pill =
        token(named.to_string(), place, kind).on_double_click(Message::Open(named.name.into()));
    told(pill, says)
}
