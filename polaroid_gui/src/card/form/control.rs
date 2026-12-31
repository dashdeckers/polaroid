//! The control of a line of a form: what is drawn for its field, and the edit it makes.

use std::fmt;
use std::rc::Rc;

use iced::advanced::widget::Id;
use iced::widget::text::Wrapping;
use iced::widget::{button, checkbox, column, row, space, text};
use iced::{Center, Element, Widget};
use polaroid_core::names::{self, Kind};
use polaroid_edit::{Edit, Place};
use polaroid_form::{Choice, Control, Field, Format, Number, Stands, any, picked, read, stepped};
use polaroid_iced::theme::field::{CODE, PAD, Tone};
use polaroid_iced::theme::{self, control, font, size, spacing};
use polaroid_iced::{field as typed_in, fitted, notch, pick, typed_pick, word};
use serde_json::{Value, json};

use crate::Form;
use crate::card::chain::{code, cross};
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

/// Returns the id of the field of the text at `place`, by which it is given the focus.
pub fn id(place: &Place) -> Id {
    format!("{place:?}").into()
}

/// Returns the control of `field` of `form` in its `dress`, whose value lies at `place` in the
/// file. As code, what holds nothing says so, and a field that has to hold something says what.
pub fn control<'a>(
    form: &'a Form,
    field: &'a Field,
    place: Place,
    looks: Looks<'a>,
    dress: Dress,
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
    let typed = move |shown: &str, tone| match (dress, field.may_be_null) {
        (Dress::Code, true) => fitted("None", shown, tone),
        (Dress::Code, false) => fitted("value", shown, tone),
        (Dress::Well, _) => well(shown, tone),
    };
    // where anything may stand, what is no list and no table is typed, before what it was read as
    if field.is_any && !shown.is_array() && !shown.is_object() {
        let (written, read) = (any::written(shown), |text: &str| Some(any::read(text)));
        let typed = typed_as(
            typed,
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
        Control::Name => code(polaroid_chain::text(looks.chain.methods, shown)).boxed(),
        Control::Object | Control::Tuple => space().boxed(),
        Control::Flag => {
            let flag = shown.as_bool();
            let turned = move |is_set: bool| Message::Edit(put(json!(is_set)));
            match dress {
                Dress::Well => checkbox(flag == Some(true))
                    .on_toggle(turned)
                    .boxed(),
                Dress::Code => {
                    let says = match flag {
                        Some(true) => "True",
                        Some(false) => "False",
                        None => "None",
                    };
                    word(says)
                        .on_press(turned(flag != Some(true)))
                        .boxed()
                }
            }
        }
        Control::Text(format) => {
            let written = shown
                .as_str()
                .unwrap_or_default();
            let read = |text: &str| Some(json!(text));
            // in a field of several lines Enter begins the next
            let wraps = (*format == Format::Lines).then_some(Wrapping::WordOrGlyph);
            let id = id(&place);
            // on a card a text is no code
            let typed = move |shown: &str, tone| {
                let field = match dress {
                    Dress::Code => typed(shown, tone),
                    Dress::Well => typed_in(placeholder, shown.to_owned(), tone).multiline(wraps),
                };
                field.id(id)
            };
            // under `Column` an expression has the name of a column, and nothing else
            let is_column = dress == Dress::Code
                && place
                    .at
                    .as_str()
                    .ends_with("/Column");
            let typed = match looks.columns() {
                offered @ [_, ..] if is_column => {
                    columns(written, offered.to_vec(), move |name| put(json!(name)))
                }
                _ => typed_as(typed, written, tone, place, looks, read, &Number::default()),
            };
            // as code a text stands in quotes, as Python writes it
            let quote = match (dress, shown.is_string()) {
                (Dress::Code, true) => "\"",
                _ => "",
            };
            row![
                code(quote),
                typed,
                code(quote)
            ]
            .align_y(Center)
            .boxed()
        }
        Control::Choice(choices) | Control::Variant(choices) => {
            choose(choices, picked(choices, shown), shown, (dress, tone), put)
        }
        // what holds no kind yet is the pick of its kind alone
        Control::Kind(kinds, _) => choose(kinds, None, shown, (dress, tone), put),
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
            plus(dress, Some(longer)).boxed()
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
            plus(dress, is_free.then_some(longer)).boxed()
        }
        Control::Ticks(choices) => {
            let ticks = ticks(choices, shown, &place, (dress, tone), true);
            column(ticks)
                .spacing(spacing::XXS)
                .boxed()
        }
        Control::Number(number) => {
            // nothing typed is null where the field may hold that
            let read = move |text: &str| match field.may_be_null && text.is_empty() {
                true => Some(Value::Null),
                false => read(text, number)
                    .ok()
                    .map(Value::Number),
            };
            typed_as(typed, &written, tone, place.clone(), looks, read, number)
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

/// Returns the plus that makes the edit `adds` returns, with the room about it that its `dress` has;
/// it takes no press where there is none.
pub fn plus<'a>(
    dress: Dress,
    adds: Option<impl Fn() -> Edit + 'a>,
) -> impl Widget<Message> + 'a {
    let on_press = adds.map(|adds| move || Message::Edit(adds()));
    let room = match dress {
        Dress::Well => PAD,
        Dress::Code => CODE.vertical(spacing::XS),
    };
    button(text("+").size(size::NOTE))
        .height(control::S)
        .padding(room)
        .style(theme::button::icon)
        .on_press_maybe_with(on_press)
}

/// Returns a pick for each of the few `choices` that the list `shown` at `place` holds, in its
/// `dress` and `tone`. Where the list `is_laid`, the cross after a pick takes it out, and a plus
/// after them adds the first that is not held. The list is put whole, so one that stands by its
/// default is written with what is changed.
pub fn ticks<'a>(
    choices: &'a [Choice],
    shown: &Value,
    place: &Place,
    (dress, tone): (Dress, Tone),
    is_laid: bool,
) -> Vec<Element<'a, Message>> {
    let held = shown
        .as_array()
        .cloned()
        .unwrap_or_default();
    let pick = |(nth, value): (usize, &Value)| {
        let mut left = held.clone();
        left.remove(nth);
        let (held, at) = (held.clone(), place.clone());
        let put = move |value: Value| {
            let mut items = held.clone();
            items[nth] = value;
            Edit::Put(at.clone(), Some(Value::Array(items)))
        };
        let pick = choose(choices, picked(choices, value), value, (dress, tone), put);
        row![
            pick,
            is_laid.then(|| cross(place.clone(), Some(Value::Array(left))))
        ]
        .spacing(spacing::XXS)
        .align_y(Center)
        .boxed()
    };
    let new = choices
        .iter()
        .map(|choice| &choice.value)
        .find(|value| !held.contains(value));
    let add = new
        .filter(|_| is_laid)
        .map(|new| {
            let (mut longer, place) = (held.clone(), place.clone());
            longer.push(new.clone());
            let put = move || Edit::Put(place.clone(), Some(Value::Array(longer.clone())));
            plus(dress, Some(put)).boxed()
        });
    held.iter()
        .enumerate()
        .map(pick)
        .chain(add)
        .collect()
}

/// Returns the pick of the kind that `field` of `form` holds, in its `dress` before what it holds
/// at `place`: a kind that is picked puts what it starts from. On a card there is none where
/// anything may stand, as the tag after the field says what it was read as. The pick stands as the
/// field does.
pub fn kinds<'a>(
    form: &'a Form,
    field: &'a Field,
    place: Place,
    dress: Dress,
) -> Option<Element<'a, Message>> {
    let Control::Kind(kinds, held) = &field.control else {
        return None;
    };
    let held = held
        .as_ref()
        .map(|(nth, _)| *nth);
    // where anything may stand, a card has a tag after the field and a call this pick before it
    let is_drawn = match field.is_any {
        true => dress == Dress::Code,
        false => held.is_some(),
    };
    let (shown, tone) = shown(form, field);
    let put = move |value: Value| Edit::Put(place.clone(), Some(value));
    is_drawn.then(|| choose(kinds, held, shown, (dress, tone), put))
}

/// Returns the pick of one of `choices` in its `dress`, which stands as `tone` and puts the value
/// of the one picked. It reads the `held`th of them. Where it holds none it reads what is `shown`
/// in its place as JSON, so that a value the place does not take is seen, and a pale word for null.
fn choose<'a>(
    choices: &'a [Choice],
    held: Option<usize>,
    shown: &Value,
    (dress, tone): (Dress, Tone),
    put: impl Fn(Value) -> Edit + 'a,
) -> Element<'a, Message> {
    // a pick is as wide as what it would read, so one that holds a choice has nothing for that
    let nothing = match (held, shown, dress) {
        (Some(_), ..) => String::new(),
        (None, Value::Null, Dress::Well) => "pick".to_owned(),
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
        Dress::Well => pick(&nothing, held, offered, tone, on_pick).boxed(),
        Dress::Code => typed_pick(&nothing, held.as_ref(), offered, on_pick).boxed(),
    }
}

/// Returns the pick of a column that holds `held` and offers `offered`, whose names `put` writes.
/// What is typed and stands in none of them is a name of its own, as a pattern of names is.
pub(super) fn columns<'a>(
    held: &str,
    offered: Vec<String>,
    put: impl Fn(String) -> Edit + 'a,
) -> Element<'a, Message> {
    let held = (!held.is_empty()).then(|| held.to_owned());
    let names = offered
        .join("\n")
        .to_lowercase();
    let put = Rc::new(move |name| Message::Edit(put(name)));
    let on_pick = Rc::clone(&put);
    typed_pick("column", held.as_ref(), offered, move |name| on_pick(name))
        .reads(move |typed| {
            let is_own = !typed.is_empty() && !names.contains(&typed.to_lowercase());
            is_own.then(|| (typed.to_owned(), put(typed.to_owned())))
        })
        .boxed()
}

/// Returns a field of text, which `field` draws, that shows `written` and is `read` as the value
/// at `place`: each text that reads is put as it is typed, and what is typed stays as it was
/// typed until the field is left. A number that is not read as text is moved by the wheel and
/// the arrow keys, by the step and within the bounds of `number`.
pub fn typed_as<'a>(
    field: impl FnOnce(&str, Tone) -> polaroid_iced::Field<'a, Message>,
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
    let field = field(shown, tone)
        .on_input(wrote)
        .on_leave(Message::Left);
    notch(field, moved).boxed()
}
