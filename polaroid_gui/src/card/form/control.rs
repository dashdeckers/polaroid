//! The control of a line of a form: what is drawn for its field, and the edit it makes.

use std::fmt;
use std::rc::Rc;

use iced::widget::text::Wrapping;
use iced::widget::{TextInput, button, checkbox, row, space, text};
use iced::{Center, Element, Widget};
use polaroid_core::names::{self, Kind};
use polaroid_edit::{Edit, Place};
use polaroid_form::{Choice, Control, Field, Format, Number, Stands, any, picked, read, stepped};
use polaroid_iced::theme::field::{PAD, Tone};
use polaroid_iced::theme::{self, font, size, spacing};
use polaroid_iced::{field as typed_in, leave, notch, pick, typed_pick};
use serde_json::{Value, json};

use crate::Form;
use crate::card::form::{kind, named, tag};
use crate::card::{Looks, Message, chain};

/// How a single value is drawn: in a well on a line of a card, or as code on a line of a call.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dress {
    Well,
    Code,
}

/// One of the choices that a pick offers: which of them it is, and how it reads.
#[derive(Clone, PartialEq)]
struct Offered(usize, String);

impl fmt::Display for Offered {
    fn fmt(
        &self,
        f: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        f.write_str(&self.1)
    }
}

/// Returns what `field` of `form` shows, and how it stands: what it holds, or its default.
pub fn shown<'a>(
    form: &'a Form,
    field: &'a Field,
) -> (&'a Value, Tone) {
    let held = form
        .args
        .pointer(field.at.as_str());
    match &field.stands {
        Stands::Default(default) => (default, Tone::Default),
        Stands::Missing => (&Value::Null, Tone::Refused),
        Stands::Given | Stands::Null => (held.unwrap_or(&Value::Null), Tone::Given),
    }
}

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
    let (shown, tone) = shown(form, field);
    let tone = match is_wrong {
        true => Tone::Refused,
        false => tone,
    };
    let written = match shown {
        Value::Null => String::new(),
        shown => shown.to_string(),
    };
    let chain = form
        .chains
        .get(&field.at);
    if let Some(chain) = chain {
        let looks = looks.within(&field.at);
        let held = held.unwrap_or(&Value::Null);
        return chain::chain(chain, held, &place, looks, form.has_cross(field));
    }
    let name = names::name(shown).filter(|named| named.kind != Kind::Hole);
    if let (Control::Name, Some(name)) = (field.control.held(), name) {
        return named(name, &place, kind(field.is_expr), looks);
    }
    let put = {
        let place = place.clone();
        move |value: Value| Edit::Put(place.clone(), Some(value))
    };
    let placeholder = match field.stands {
        Stands::Null => "null",
        _ => "",
    };
    let well =
        move |shown: &str, tone| typed_in(placeholder, shown.to_owned(), tone).font(font::MONO);
    // where anything may stand, what is no list and no table is typed, before what it was read as
    if field.is_any && !shown.is_array() && !shown.is_object() {
        let (written, read) = (any::written(shown), |text: &str| Some(any::read(text)));
        let typed = typed_as(
            well,
            &written,
            tone,
            place.clone(),
            looks,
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
        Control::Object | Control::Tuple => space().boxed(),
        Control::Flag => checkbox(shown == &json!(true))
            .on_toggle(move |is_set| Message::Edit(put(json!(is_set))))
            .boxed(),
        Control::Text(format) => {
            let held = shown
                .as_str()
                .unwrap_or_default();
            // in a field of several lines Enter begins the next
            let wraps = (*format == Format::Lines).then_some(Wrapping::WordOrGlyph);
            let field = typed_in(placeholder, held, tone)
                .multiline(wraps)
                .on_input(move |text| Message::Edit(put(json!(text))));
            leave(field, None).boxed()
        }
        Control::Choice(choices) | Control::Variant(choices) => choose(
            choices,
            picked(choices, shown),
            shown,
            (Dress::Well, tone),
            put,
        ),
        // the list is put whole, so one that stands by its default is written with what is added
        Control::List(new) => {
            let longer = move || {
                let mut items = shown
                    .as_array()
                    .cloned()
                    .unwrap_or_default();
                items.push(new.clone());
                put(Value::Array(items))
            };
            plus(Some(longer)).boxed()
        }
        // a new entry has no name until one is typed, and only one waits for its name
        Control::Map(new) => {
            let is_free = shown
                .get("")
                .is_none();
            let longer = move || {
                let mut entries = shown
                    .as_object()
                    .cloned()
                    .unwrap_or_default();
                entries.insert(String::new(), new.clone());
                put(Value::Object(entries))
            };
            plus(is_free.then_some(longer)).boxed()
        }
        Control::Number(number) => {
            let read = numeral(number, field.may_be_null);
            typed_as(well, &written, tone, place.clone(), looks, read, number)
        }
        _ => {
            let read = |text: &str| serde_json::from_str(text).ok();
            typed_as(
                well,
                &written,
                tone,
                place.clone(),
                looks,
                read,
                &Number::default(),
            )
        }
    }
}

/// Returns the plus that makes the edit `adds` returns; it takes no press where there is none.
fn plus<'a>(adds: Option<impl Fn() -> Edit + 'a>) -> impl Widget<Message> + 'a {
    let on_press = adds.map(|adds| move || Message::Edit(adds()));
    button(text("+").size(size::NOTE))
        .padding(PAD)
        .style(theme::button::icon)
        .on_press_maybe_with(on_press)
}

/// Returns how what is typed into the field of a `number` is read: as that number, and nothing
/// typed as null where the field `may_be_null`.
pub fn numeral(
    number: &Number,
    may_be_null: bool,
) -> impl Fn(&str) -> Option<Value> {
    move |text| match may_be_null && text.is_empty() {
        true => Some(Value::Null),
        false => read(text, number)
            .ok()
            .map(Value::Number),
    }
}

/// Returns the pick of one of `choices` in its `dress`, which stands as `tone` and puts the value
/// of the one picked. It reads the `held`th of them. Where it holds none it reads what is `shown`
/// in its place as JSON, so that a value the place does not take is seen.
pub fn choose<'a>(
    choices: &'a [Choice],
    held: Option<usize>,
    shown: &Value,
    (dress, tone): (Dress, Tone),
    put: impl Fn(Value) -> Edit + 'a,
) -> Element<'a, Message> {
    // a pick is as wide as what it would read, so one that holds a choice has nothing for that
    let nothing = match (held, shown, dress) {
        (Some(_), ..) | (None, Value::Null, Dress::Well) => String::new(),
        (None, Value::Null, Dress::Code) => "None".to_owned(),
        (None, shown, _) => shown.to_string(),
    };
    let offered: Vec<_> = choices
        .iter()
        .enumerate()
        .map(|(nth, choice)| {
            let tagged = choice
                .value
                .get(&choice.label);
            let says = match (dress, tagged) {
                // a tag reads as Python writes it
                (Dress::Code, Some(_)) => polaroid_chain::tag(&choice.label).0,
                _ => &choice.label,
            };
            Offered(nth, says.to_owned())
        })
        .collect();
    let held = held
        .and_then(|nth| offered.get(nth))
        .cloned();
    let on_pick = move |Offered(nth, _)| {
        let value = choices[nth]
            .value
            .clone();
        Message::Edit(put(value))
    };
    match dress {
        Dress::Well => pick(nothing, held, offered, tone, on_pick).boxed(),
        Dress::Code => typed_pick(&nothing, held.as_ref(), offered, on_pick).boxed(),
    }
}

/// Returns a field of text, which `field` draws, that shows `written` and is `read` as the value
/// at `place`: each text that reads is put as it is typed, and what is typed stays as it was
/// typed until the field is left. A number that is not read as text is moved by the wheel and
/// the arrow keys, by the step and within the bounds of `number`.
pub fn typed_as<'a>(
    field: impl FnOnce(&str, Tone) -> TextInput<'a, Message>,
    written: &str,
    tone: Tone,
    place: Place,
    looks: Looks<'a>,
    read: impl Fn(&str) -> Option<Value> + 'a,
    number: &Number,
) -> Element<'a, Message> {
    let typed = looks
        .typed
        .filter(|(at, _)| **at == place.at)
        .map(|(_, text)| text);
    // what is typed and does not read is in no file
    let tone = match typed {
        Some(typed) if read(typed).is_none() => Tone::Unsaved,
        _ => tone,
    };
    let shown = typed.unwrap_or(written);
    let read = Rc::new(read);
    let wrote = {
        let read = Rc::clone(&read);
        move |text: String| {
            let edit = read(&text).map(|value| Edit::Put(place.clone(), Some(value)));
            Message::Wrote(place.at.clone(), text, edit)
        }
    };
    let moved = {
        let (shown, wrote, number) = (shown.to_owned(), wrote.clone(), *number);
        move |notches: i32| {
            let text = stepped(&shown, notches.into(), &number)?;
            (read(&text)? != json!(text)).then(|| wrote(text))
        }
    };
    let field = field(shown, tone).on_input(wrote);
    notch(leave(field, Message::Left), moved).boxed()
}
