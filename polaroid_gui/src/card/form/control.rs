//! The control of a line of a form: what is drawn for its field, and the edit it makes.

use std::rc::Rc;

use iced::widget::{button, checkbox, row, space, text};
use iced::{Center, Element, Widget};
use polaroid_core::Pointer;
use polaroid_core::names::{Kind, reference};
use polaroid_edit::{Edit, Place};
use polaroid_form::{Choice, Control, Field, Number, Stands, any, picked, read, stepped};
use polaroid_iced::theme::field::{PAD, Tone};
use polaroid_iced::theme::{self, font, size, spacing};
use polaroid_iced::{field as typed_in, leave, notch, pick};
use serde_json::{Value, json};

use crate::Form;
use crate::card::form::{kind, named, tag};
use crate::card::{Looks, Message, chain};

/// Returns the control of `field` of `form`, whose value lies at `place` in the file.
pub fn control<'a>(
    form: &'a Form,
    field: &'a Field,
    place: Place,
    looks: Looks<'a>,
    is_wrong: bool,
) -> Element<'a, Message> {
    let held = form
        .args
        .pointer(field.at.as_str());
    let typed = looks
        .typed
        .filter(|(at, _)| **at == place.at)
        .map(|(_, text)| text);
    let (shown, tone) = match &field.stands {
        Stands::Default(default) => (default, Tone::Default),
        Stands::Missing => (&Value::Null, Tone::Refused),
        Stands::Given | Stands::Null => (held.unwrap_or(&Value::Null), Tone::Given),
    };
    let tone = match is_wrong {
        true => Tone::Refused,
        false => tone,
    };
    let written = match shown {
        Value::Null => String::new(),
        shown => shown.to_string(),
    };
    let at = place.at.clone();
    let chain = form
        .chains
        .get(&field.at);
    if let Some(chain) = chain {
        return chain::chain(chain, held.unwrap_or(&Value::Null), &place, looks);
    }
    let name = reference(shown).filter(|named| named.kind != Kind::Hole);
    if let (Control::Name, Some(name)) = (field.control.held(), name) {
        return named(name, &place, kind(field.is_expr), looks);
    }
    let put = {
        let place = place.clone();
        move |value: Value| Edit::Put(place.clone(), Some(value))
    };
    // where anything may stand, what is no list and no table is typed, before what it was read as
    if field.is_any && !shown.is_array() && !shown.is_object() {
        let (written, read) = (any::written(shown), |text: &str| Some(any::read(text)));
        let typed = typed_as(
            (field, at),
            written,
            tone,
            typed,
            put,
            read,
            &Number::default(),
        );
        return row![
            typed,
            tag(shown, &place, looks)
        ]
        .spacing(spacing::XXS)
        .align_y(Center)
        .boxed();
    }
    match field.control.held() {
        // a hole is read as it is written, and is lifted off the rail of its card
        Control::Name => text(polaroid_chain::text(looks.chain.methods, shown))
            .font(font::MONO)
            .size(size::TEXT)
            .boxed(),
        Control::Object | Control::Tuple | Control::Map(_) | Control::Keyed(_) => space().boxed(),
        Control::Flag => checkbox(shown == &json!(true))
            .on_toggle(move |is_set| Message::Edit(put(json!(is_set))))
            .boxed(),
        Control::Text(_) => {
            let held = shown
                .as_str()
                .unwrap_or_default();
            typed_in("", held, tone)
                .on_input(move |text| Message::Edit(put(json!(text))))
                .boxed()
        }
        Control::Choice(choices) | Control::Variant(choices) => choice(choices, shown, tone, put),
        // the list is put whole, so one that stands by its default is written with what is added
        Control::List(new) => {
            let mut items = shown
                .as_array()
                .cloned()
                .unwrap_or_default();
            items.push(new.clone());
            button(text("+").size(size::NOTE))
                .padding(PAD)
                .style(theme::button::icon)
                .on_press(Message::Edit(put(Value::Array(items))))
                .boxed()
        }
        Control::Number(number) => {
            let read = move |text: &str| {
                read(text, number)
                    .ok()
                    .map(Value::Number)
            };
            typed_as((field, at), written, tone, typed, put, read, number)
        }
        // what has no control of its own yet is its JSON as text
        _ => {
            let read = |text: &str| serde_json::from_str(text).ok();
            typed_as(
                (field, at),
                written,
                tone,
                typed,
                put,
                read,
                &Number::default(),
            )
        }
    }
}

/// Returns a pick of `choices` that holds the one `shown` is, and puts the value of the one picked.
fn choice<'a>(
    choices: &'a [Choice],
    shown: &Value,
    tone: Tone,
    put: impl Fn(Value) -> Edit + 'a,
) -> Element<'a, Message> {
    let label = |choice: &Choice| choice.label.clone();
    let held = picked(choices, shown)
        .and_then(|nth| choices.get(nth))
        .map(label);
    let offered = choices
        .iter()
        .map(label)
        .collect();
    let on_pick = move |picked: String| {
        let value = choices
            .iter()
            .find(|choice| choice.label == picked)
            .map(|choice| choice.value.clone());
        Message::Edit(put(value.unwrap_or_default()))
    };
    pick("", held, offered, tone, on_pick).boxed()
}

/// Returns a field of text, of the field that lies `at` in the file, that is `read` as a value:
/// each text that reads is put, as it is typed. A number in it is moved by the wheel and the
/// arrow keys, by the step and within the bounds of `number`.
fn typed_as<'a>(
    (field, at): (&'a Field, Pointer),
    written: String,
    tone: Tone,
    typed: Option<&'a str>,
    put: impl Fn(Value) -> Edit + 'a,
    read: impl Fn(&str) -> Option<Value> + 'a,
    number: &Number,
) -> Element<'a, Message> {
    // what is typed and does not read is in no file
    let tone = match typed {
        Some(typed) if read(typed).is_none() => Tone::Unsaved,
        _ => tone,
    };
    let placeholder = match field.stands {
        Stands::Null => "null",
        _ => "",
    };
    let wrote = Rc::new(move |text: String| {
        let edit = read(&text).map(&put);
        Message::Wrote(at.clone(), text, edit)
    });
    let shown = typed.map_or(written, str::to_owned);
    let moved = {
        let (shown, wrote, number) = (shown.clone(), Rc::clone(&wrote), *number);
        move |notches: i32| stepped(&shown, notches.into(), &number).map(|text| wrote(text))
    };
    let input = typed_in(placeholder, shown, tone)
        .font(font::MONO)
        .on_input(move |text| wrote(text));
    leave(notch(input, moved), Message::Left).boxed()
}
