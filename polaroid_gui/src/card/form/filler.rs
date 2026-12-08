//! What a slot holds beside what its control draws: a name with a socket for each hole it is
//! to be given, a hole, or what is typed where anything may stand, with what it was read as.

use iced::widget::{button, row, text};
use iced::{Center, Element, Widget};
use polaroid_core::names::{Kind, Reference, holes_in, reference};
use polaroid_edit::{Edit, Place};
use polaroid_form::{Number, any, stepped};
use polaroid_iced::theme::field::Tone;
use polaroid_iced::theme::{self, size, spacing};
use polaroid_iced::{fitted, leave, notch};
use serde_json::{Value, json};

use super::{Looks, slot, token};
use crate::card::Message;
use crate::card::chain::code;

/// Returns a field of code that shows `written` and puts what `read` makes of what is typed in
/// it at `place`; what is typed stays as it was typed until the field is left. A number that
/// is not read as text is moved by the wheel and the arrow keys.
pub fn typed<'a>(
    written: &str,
    place: Place,
    looks: Looks<'a>,
    read: fn(&str) -> Value,
) -> Element<'a, Message> {
    let shown = looks
        .typed
        .filter(|(at, _)| **at == place.at)
        .map_or(written, |(_, text)| text);
    let wrote = move |text: String| {
        let edit = Edit::Put(place.clone(), Some(read(&text)));
        Message::Wrote(place.at.clone(), text, Some(edit))
    };
    let moved = {
        let (shown, wrote) = (shown.to_owned(), wrote.clone());
        move |notches: i32| {
            let text = stepped(&shown, notches.into(), &Number::default())?;
            (read(&text) != json!(text)).then(|| wrote(text))
        }
    };
    let field = fitted("value", shown, Tone::Given).on_input(wrote);
    leave(notch(field, moved), Message::Left).boxed()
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

/// Returns the name `named` that the slot at `place` holds: its pill, and after it a socket
/// for each hole of the function it names, in the order they first stand in its body.
pub fn named<'a>(
    named: Reference<'a>,
    place: &Place,
    kind: Kind,
    looks: Looks<'a>,
) -> Element<'a, Message> {
    let pill = token(named.to_string(), place, kind);
    let body = looks
        .document
        .expressions
        .get(named.name);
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
            typed(&any::written(given), place.clone(), looks, any::read),
            tag(given, place, looks)
        ]
        .spacing(spacing::XXS)
        .align_y(Center)
        .boxed(),
    }
}
