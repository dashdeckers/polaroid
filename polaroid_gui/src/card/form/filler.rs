//! What a slot holds beside what its control draws: a name with a socket for each hole it is
//! to be given, a hole, or JSON that is typed.

use iced::widget::row;
use iced::{Center, Element, Widget};
use polaroid_core::names::{Kind, Reference, holes_in, reference};
use polaroid_edit::{Edit, Place};
use polaroid_iced::theme::field::Tone;
use polaroid_iced::theme::spacing;
use polaroid_iced::{fitted, leave};
use serde_json::{Value, json};

use super::{Looks, slot, token};
use crate::card::Message;
use crate::card::chain::code;

/// Returns a field of code that shows `written` and puts what `read` makes of what is typed in
/// it at `place`; what is typed stays as it was typed until the field is left.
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
    leave(
        fitted("value", shown, Tone::Given).on_input(wrote),
        Message::Left,
    )
    .boxed()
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
/// it is written, and anything else as JSON, where what is typed and is no JSON is text.
pub fn filler<'a>(
    given: &'a Value,
    place: &Place,
    looks: Looks<'a>,
) -> Element<'a, Message> {
    let written = match given {
        Value::Null => String::new(),
        given => given.to_string(),
    };
    match reference(given) {
        Some(hole) if hole.kind == Kind::Hole => code(hole.to_string()).boxed(),
        Some(name) => named(name, place, Kind::Hole, looks),
        None => typed(&written, place.clone(), looks, |text| match text {
            "" => Value::Null,
            text => serde_json::from_str(text).unwrap_or_else(|_| json!(text)),
        }),
    }
}
