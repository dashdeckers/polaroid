//! A value of a call as code: a text in quotes, a number, `True` or `False`, one of a few
//! words, a list in brackets, an object as its fields after their names, and `None` where
//! nothing is held.

use std::fmt;

use iced::widget::{column, container, row};
use iced::{Center, Element, Widget, padding};
use polaroid_chain::literal_of;
use polaroid_edit::{Edit, Place};
use polaroid_form::{Control, Field, Number, read};
use polaroid_iced::theme::spacing;
use polaroid_iced::{Sign, fitted, fitted_pick, signed, word};
use serde_json::{Value, json};

use super::{call, code, link, listed, plus};
use crate::card::Message;
use crate::card::form::{
    Looks,
    control,
    handle,
    is_slot,
    kind,
    offered,
    said,
    shown,
    slot,
    typed,
    typed_as,
    under,
};
use crate::{Chain, Form};

/// The tag of a variant as its pick offers it: `pl` for a data type that is named outright,
/// as Python has one.
#[derive(Clone, PartialEq)]
struct Tag(String);

impl fmt::Display for Tag {
    fn fmt(
        &self,
        f: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        f.write_str(match self.0.as_str() {
            "Literal" => "pl",
            tag => tag,
        })
    }
}

/// Returns the field of the plain literal at `place`, which reads `typed` as Python writes it.
pub fn literal<'a>(
    typed_in: &'a str,
    place: &Place,
    looks: Looks<'a>,
) -> Element<'a, Message> {
    typed(typed_in, under(place, "/Literal"), looks, literal_of)
}

/// Returns the cross that puts nothing at `place`, where `field` of `form` may hold nothing
/// and holds something.
fn cleared<'a>(
    form: &Form,
    field: &Field,
    place: &Place,
) -> Option<Element<'a, Message>> {
    let (shown, _) = shown(form, field);
    (field.may_be_null && !shown.is_null()).then(|| {
        signed(Sign::Cross, false)
            .on_press(Message::Edit(Edit::Put(place.clone(), Some(Value::Null))))
            .boxed()
    })
}

/// Returns the one value of the field of `row` of `form`, which lies at `root`, in its slot:
/// a chain as its one line, and anything else as `single` has it.
fn slotted<'a>(
    form: &'a Form,
    row: usize,
    root: &Place,
    looks: Looks<'a>,
) -> Element<'a, Message> {
    let Some(field) = form.fields.get(row) else {
        return code("").boxed();
    };
    let place = under(root, field.at.as_str());
    let (shown, _) = shown(form, field);
    let line = form
        .chains
        .get(&field.at)
        .and_then(|chain| chain.lines.first());
    let typed = line.and_then(|line| {
        line.call
            .as_ref()?
            .typed
            .as_ref()
    });
    let drawn = match (typed, line) {
        // a literal is typed bare, as Python takes it for an expression
        (Some(typed), _) => literal(typed, &place, looks.within(&field.at)),
        (None, Some(line)) => link(line, shown, &place, looks.within(&field.at)),
        (None, None) => single(form, field, place.clone(), looks),
    };
    // on its line a value has no name, so what is typed there says what it is for
    let says = match (typed, line) {
        (None, Some(_)) => None,
        _ => field
            .help
            .as_deref(),
    };
    looks
        .help
        .of(slot(drawn, &place, kind(field.is_expr), looks), says)
}

/// Returns what stands before and after what a variant holds in the field of `part` of `form`:
/// a dot after `pl`, nothing about a tuple, which has brackets of its own, and else brackets.
fn around(
    form: &Form,
    part: usize,
) -> (&'static str, &'static str) {
    let Some(field) = form
        .fields
        .get(part)
    else {
        return ("", "");
    };
    let tag = field
        .at
        .keys()
        .last();
    match (tag.as_deref(), field.control.held()) {
        (Some("Literal"), Control::Variant(_)) => (".", ""),
        (_, Control::Tuple) => ("", ""),
        _ => ("(", ")"),
    }
}

/// Returns the field of `row` of `form`, which lies at `root`, on one line, as the line of a
/// call has it: a list as its items in brackets, a variant as its tag before what it holds,
/// and a single value before the cross that puts nothing where it may be left out.
pub fn view<'a>(
    form: &'a Form,
    row: usize,
    root: &Place,
    looks: Looks<'a>,
) -> Element<'a, Message> {
    let Some(field) = form.fields.get(row) else {
        return code("").boxed();
    };
    let (shown, _) = shown(form, field);
    let parts = form.parts(row);
    let items = |open, close| {
        let items = parts
            .iter()
            .map(|&part| view(form, part, root, looks));
        row![
            code(open),
            listed(items),
            code(close)
        ]
        .align_y(Center)
        .boxed()
    };
    let single = || slotted(form, row, root, looks);
    let drawn = match (field.control.held(), &parts[..]) {
        (Control::List(_), _) if shown.is_array() => items("[", "]"),
        (Control::Tuple, _) if shown.is_array() => items("(", ")"),
        (Control::Variant(_), &[part]) => {
            let (open, close) = around(form, part);
            row![single(), items(open, close)]
                .align_y(Center)
                .boxed()
        }
        _ => single(),
    };
    let cross = cleared(form, field, &under(root, field.at.as_str())).filter(|_| {
        !form
            .chains
            .contains_key(&field.at)
    });
    row![drawn, cross]
        .align_y(Center)
        .boxed()
}

/// Returns the single value of `field` of `form`, which lies at `place`, as code. What has no
/// drawing as code is the card's control.
fn single<'a>(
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
    match field.control.held() {
        Control::Text(_) => {
            let read = |text: &str| Some(json!(text));
            let (written, quote) = match shown.as_str() {
                Some(written) => (written, "\""),
                None => ("", ""),
            };
            let typed = typed_as(typed, written, tone, place, looks, read, &Number::default());
            // text stands in quotes, as Python writes it
            row![
                code(quote),
                typed,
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
            typed_as(typed, &written, tone, place, looks, read, number)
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
        Control::Variant(choices) => {
            let (held, offered, on_pick) = offered(choices, shown, put);
            let offered = offered
                .into_iter()
                .map(Tag)
                .collect();
            fitted_pick("None", held.map(Tag), offered, move |Tag(picked)| {
                on_pick(picked)
            })
            .boxed()
        }
        Control::List(_) | Control::Tuple | Control::Object if shown.is_null() => {
            code("None").boxed()
        }
        _ => control(form, field, place, looks, false),
    }
}

/// Returns `content` as what lifts what the field of `row` of `form`, which lies at `root`,
/// holds, where that is a slot that holds something.
fn lifting<'a>(
    content: Element<'a, Message>,
    form: &'a Form,
    row: usize,
    root: &Place,
    looks: Looks<'a>,
) -> Element<'a, Message> {
    let Some(field) = form.fields.get(row) else {
        return content;
    };
    let held = form
        .args
        .pointer(field.at.as_str())
        .filter(|held| !held.is_null() && is_slot(field.control.held()));
    match held {
        Some(held) => {
            let (place, said) = (
                under(root, field.at.as_str()),
                said(held, field.is_expr, looks),
            );
            handle(content, &place, kind(field.is_expr), said)
        }
        None => content,
    }
}

/// Returns the field of `row` of `form`, which lies at `root`, laid out after its `name`, as
/// an argument of a call and a field of an object are: the name says what the field is for,
/// and lifts what it holds.
pub fn named<'a>(
    name: &str,
    form: &'a Form,
    row: usize,
    root: &Place,
    looks: Looks<'a>,
) -> Element<'a, Message> {
    let says = form
        .fields
        .get(row)
        .and_then(|field| {
            field
                .help
                .as_deref()
        });
    let name = looks
        .help
        .of(code(format!("{name}=")), says);
    let name = lifting(name, form, row, root, looks);
    laid(Some(name), form, row, root, looks)
}

/// Returns the parts of the field of `row` of `form`, which lies at `root`, each laid out:
/// the fields of an object after their names.
fn lines<'a>(
    form: &'a Form,
    row: usize,
    root: &Place,
    looks: Looks<'a>,
) -> Vec<Element<'a, Message>> {
    let is_object = form
        .fields
        .get(row)
        .is_some_and(|field| field.control.held() == &Control::Object);
    let laid = |part: usize| {
        let key = form
            .fields
            .get(part)
            .filter(|_| is_object)
            .and_then(|field| {
                field
                    .at
                    .keys()
                    .last()
            });
        match key {
            Some(key) => named(&key, form, part, root, looks),
            None => laid(None, form, part, root, looks),
        }
    };
    form.parts(row)
        .into_iter()
        .map(laid)
        .collect()
}

/// Returns the field of `row` of `form`, which lies at `root`, laid out after what stands
/// `before` it: on that line where it is one line, and else one step in under it, an item of
/// a list to a line after its grip, a field of an object after its name, what a variant holds
/// after its tag, and a chain as its lines. A list ends in a plus that adds an item, and what
/// holds nothing in one that starts it. An object that nothing stands before is in brackets,
/// and a call that is alone on the line ends in the sign that lays it out.
pub fn laid<'a>(
    before: Option<Element<'a, Message>>,
    form: &'a Form,
    row: usize,
    root: &Place,
    looks: Looks<'a>,
) -> Element<'a, Message> {
    let Some(field) = form.fields.get(row) else {
        return code("").boxed();
    };
    let place = under(root, field.at.as_str());
    let (shown, _) = shown(form, field);
    let parts = form.parts(row);
    let within = looks.within(&field.at);
    let alone = form
        .chains
        .get(&field.at)
        .and_then(Chain::alone);
    // a call that is alone stands on the line of its argument until it is laid out
    let chain = form
        .chains
        .get(&field.at)
        .filter(|chain| match alone {
            Some(call) => call::laid(call, within) == Some(true),
            None => !chain.is_plain(),
        });
    let plus = |put: Value| {
        plus()
            .on_press(Message::Edit(Edit::Put(place.clone(), Some(put))))
            .boxed()
    };
    let longer = |new: &Value| {
        let mut items = shown
            .as_array()
            .cloned()
            .unwrap_or_default();
        items.push(new.clone());
        Value::Array(items)
    };
    let (open, lines, close) = match (chain, field.control.held(), &parts[..]) {
        (Some(chain), ..) => {
            let chain = super::chain(chain, shown, &place, within);
            (None, vec![chain], None)
        }
        (None, Control::List(new), &[_, ..]) => {
            let items = parts
                .iter()
                .map(|&item| {
                    let grip = lifting(signed(Sign::Grip, false).boxed(), form, item, root, looks);
                    let cross = form
                        .fields
                        .get(item)
                        .map(|field| {
                            let at = under(root, field.at.as_str());
                            signed(Sign::Cross, false).on_press(Message::Edit(Edit::Put(at, None)))
                        });
                    row![
                        laid(Some(grip), form, item, root, looks),
                        cross
                    ]
                    .spacing(spacing::XXS)
                    .boxed()
                });
            let lines = items
                .chain([plus(longer(new))])
                .collect();
            (Some(code("[").boxed()), lines, Some("]"))
        }
        (None, Control::Tuple, _) if !form.is_plain(row) => (
            Some(code("(").boxed()),
            lines(form, row, root, looks),
            Some(")"),
        ),
        (None, Control::Object, &[_, ..]) => {
            let (open, close) = match before {
                Some(_) => (None, None),
                None => (Some(code("(").boxed()), Some(")")),
            };
            (open, lines(form, row, root, looks), close)
        }
        (None, Control::Variant(_), &[part]) if !form.is_plain(row) => {
            let tag = slotted(form, row, root, looks);
            let (open, close) = around(form, part);
            // a data type that is named outright is laid out after `pl.`, in its place
            if close.is_empty() {
                let before = row![
                    before,
                    row![tag, code(open)].align_y(Center)
                ]
                .spacing(spacing::XS)
                .align_y(Center);
                return laid(Some(before.boxed()), form, part, root, looks);
            }
            let holds = form
                .fields
                .get(part)
                .is_some_and(|field| field.control.held() == &Control::Object);
            let lines = match holds {
                true => lines(form, part, root, looks),
                false => vec![laid(
                    None, form, part, root, looks,
                )],
            };
            (
                Some(
                    row![tag, code(open)]
                        .align_y(Center)
                        .boxed(),
                ),
                lines,
                Some(close),
            )
        }
        _ => {
            let value = match (field.control.held(), shown) {
                // what holds nothing and is no single value is started by a plus
                (Control::List(_) | Control::Tuple | Control::Object, Value::Null) => row![
                    code("None"),
                    plus(field.start.clone())
                ]
                .align_y(Center)
                .boxed(),
                (Control::List(new), _) => row![
                    code("["),
                    plus(longer(new)),
                    code("]"),
                    cleared(form, field, &place)
                ]
                .align_y(Center)
                .boxed(),
                _ => view(form, row, root, looks),
            };
            let lay = alone.and_then(|call| call::sign(call, false, within));
            return row![before, value, lay]
                .spacing(spacing::XS)
                .align_y(Center)
                .boxed();
        }
    };
    block(
        row![
            before,
            open,
            cleared(form, field, &place)
        ]
        .spacing(spacing::XS)
        .align_y(Center)
        .boxed(),
        lines,
        close,
    )
}

/// Returns `head` over `lines` one step in, and under them what closes them.
pub fn block<'a>(
    head: Element<'a, Message>,
    lines: Vec<Element<'a, Message>>,
    close: Option<&'a str>,
) -> Element<'a, Message> {
    column![
        head,
        container(column(lines).spacing(spacing::XXS)).padding(padding::left(spacing::M)),
        close.map(code)
    ]
    .spacing(spacing::XXS)
    .boxed()
}
