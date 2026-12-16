//! A value of a call that is no expression, as code: text in quotes, a number, `True` or
//! `False`, one of a few words, and `None` where nothing is held.

use iced::widget::row;
use iced::{Center, Element, Widget};
use polaroid_edit::{Edit, Place};
use polaroid_form::{Control, Field, Number, Stands, read};
use polaroid_iced::{Sign, fitted, fitted_pick, signed, word};
use serde_json::{Value, json};

use super::code;
use crate::Form;
use crate::card::Message;
use crate::card::form::{Looks, control, offered, shown, typed_as};

/// Returns the value of `field` of `form`, which lies at `place`, as code, and after it the
/// cross that puts nothing where it may be left out. What has no drawing as code is the
/// card's control.
pub fn view<'a>(
    form: &'a Form,
    field: &'a Field,
    place: Place,
    looks: Looks<'a>,
) -> Element<'a, Message> {
    let (shown, tone) = shown(form, field);
    let put = {
        let place = place.clone();
        move |value: Value| Edit::Put(place.clone(), Some(value))
    };
    // what holds nothing says so, and a field that has to hold something says what
    let nothing = match field.may_be_null {
        true => "None",
        false => "value",
    };
    let typed = |shown: &str, tone| fitted(nothing, shown, tone);
    let value = match field.control.held() {
        Control::Text(_) => {
            let read = |text: &str| Some(json!(text));
            let (written, quote) = match shown.as_str() {
                Some(written) => (written, "\""),
                None => ("", ""),
            };
            // text stands in quotes, as Python writes it
            row![
                code(quote),
                typed_as(
                    typed,
                    written,
                    tone,
                    place.clone(),
                    looks,
                    read,
                    &Number::default()
                ),
                code(quote)
            ]
            .align_y(Center)
            .boxed()
        }
        Control::Number(number) => {
            let read = move |text: &str| {
                read(text, number)
                    .ok()
                    .map(Value::Number)
            };
            let written = match shown {
                Value::Null => String::new(),
                shown => shown.to_string(),
            };
            typed_as(typed, &written, tone, place.clone(), looks, read, number)
        }
        Control::Flag => {
            let (says, turned) = match shown.as_bool() {
                Some(true) => ("True", false),
                Some(false) => ("False", true),
                None => ("None", true),
            };
            word(says)
                .on_press(Message::Edit(put(json!(turned))))
                .boxed()
        }
        Control::Choice(choices) => {
            let (held, offered, on_pick) = offered(choices, shown, put);
            fitted_pick("None", held, offered, on_pick).boxed()
        }
        _ => return control(form, field, place, looks, false),
    };
    let cross = (field.may_be_null && field.stands != Stands::Null).then(|| {
        signed(Sign::Cross, false).on_press(Message::Edit(Edit::Put(place, Some(Value::Null))))
    });
    row![value, cross]
        .align_y(Center)
        .boxed()
}
