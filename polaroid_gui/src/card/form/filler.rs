//! What a slot holds beside what its control draws: a name with a socket for each hole it is
//! to be given, a hole, or what is typed where anything may stand, with what it was read as.

use iced::widget::{button, row, text};
use iced::{Center, Element, Widget};
use polaroid_core::names::{Kind, Reference, holes_in, reference};
use polaroid_edit::{Edit, Place};
use polaroid_form::{Number, any};
use polaroid_iced::theme::field::Tone;
use polaroid_iced::theme::{self, size, spacing};
use polaroid_iced::{fitted, told};
use serde_json::Value;

use super::{Looks, said, slot, token, typed_as};
use crate::card::Message;
use crate::card::chain::code;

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
/// while the cursor rests on it and tells of a double press, and after it a socket for each
/// hole of the function it names, in the order they first stand in its body.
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
    let pill = told(pill, says);
    let mut holes: Vec<&str> = Vec::new();
    for hole in body
        .into_iter()
        .flat_map(holes_in)
    {
        if !holes.contains(&hole) {
            holes.push(hole);
        }
    }
    if holes.is_empty() {
        return pill;
    }
    let sockets = holes
        .into_iter()
        .map(|hole| {
            let at = Place {
                root: place.root.clone(),
                at: place
                    .at
                    .join("with")
                    .join(hole),
            };
            let given = named
                .with
                .and_then(|with| with.get(hole))
                .unwrap_or(&Value::Null);
            row![
                code(format!("{hole}=")),
                slot(filler(given, &at, looks), &at, Kind::Hole, looks)
            ]
            .align_y(Center)
            .boxed()
        });
    row![
        pill,
        code("("),
        row(sockets)
            .spacing(spacing::XS)
            .align_y(Center),
        code(")")
    ]
    .spacing(spacing::XXS)
    .align_y(Center)
    .boxed()
}

/// Returns what the socket at `place` holds, `given`: a name as `named` draws it, a hole as
/// it is written, and anything else as it is typed where anything may stand, before its tag.
pub fn filler<'a>(
    given: &'a Value,
    place: &Place,
    looks: Looks<'a>,
) -> Element<'a, Message> {
    match reference(given) {
        Some(hole) if hole.kind == Kind::Hole => code(hole.to_string()).boxed(),
        Some(name) => named(name, place, Kind::Hole, looks),
        None => row![
            typed("value", &any::written(given), place, looks, any::read),
            tag(given, place, looks)
        ]
        .spacing(spacing::XXS)
        .align_y(Center)
        .boxed(),
    }
}
