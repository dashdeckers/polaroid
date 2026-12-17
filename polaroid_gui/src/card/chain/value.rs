//! A value of a call as code: a text in quotes, a number, `True` or `False`, one of a few
//! words, a list in brackets, an object as its fields after their names, and `None` where
//! nothing is held.

use iced::widget::{column, container, row};
use iced::{Center, Element, Widget, padding};
use polaroid_chain::literal_of;
use polaroid_edit::{Edit, Place};
use polaroid_form::{Control, Field, Number, read};
use polaroid_iced::theme::spacing;
use polaroid_iced::{Sign, fitted, fitted_pick, signed, word};
use serde_json::{Value, json};

use super::{code, link, listed, plus};
use crate::Form;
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

/// Returns the field of `row` of `form`, which lies at `root`, on one line, as the line of a
/// call has it: a chain as its one line, a list as its items in brackets, and a single value
/// before the cross that puts nothing where it may be left out.
pub fn view<'a>(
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
    let drawn = match (typed, line, field.control.held()) {
        // a literal is typed bare, as Python takes it for an expression
        (Some(typed), ..) => literal(typed, &place, looks.within(&field.at)),
        (None, Some(line), _) => link(line, shown, &place, looks.within(&field.at)),
        (None, None, Control::List(_) | Control::Tuple) if shown.is_array() => {
            let (open, close) = brackets(field);
            let items = form
                .parts(row)
                .into_iter()
                .map(|item| view(form, item, root, looks));
            return row![
                code(open),
                listed(items),
                code(close)
            ]
            .align_y(Center)
            .boxed();
        }
        (None, None, _) => single(form, field, place.clone(), looks),
    };
    // on its line a value has no name, so what is typed there says what it is for
    let says = match (typed, line) {
        (None, Some(_)) => None,
        _ => field
            .help
            .as_deref(),
    };
    let drawn = looks
        .help
        .of(slot(drawn, &place, kind(field.is_expr), looks), says);
    row![
        drawn,
        cleared(form, field, &place).filter(|_| line.is_none())
    ]
    .align_y(Center)
    .boxed()
}

/// Returns the brackets of `field`: square about a list, and round about what has a set length.
fn brackets(field: &Field) -> (&'static str, &'static str) {
    match field.control.held() {
        Control::List(_) => ("[", "]"),
        _ => ("(", ")"),
    }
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

/// Returns the field of `row` of `form`, which lies at `root`, laid out after its `name`: on
/// the line of its name where it is one line, and else one step in under it, an item of a
/// list to a line after its grip, a field of an object after its name, and a chain as its
/// lines. A list ends in a plus that adds an item, and what holds nothing in one that starts
/// it. What has no name stands in brackets.
pub fn laid<'a>(
    name: Option<&str>,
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
    let held = field.control.held();
    let before = name.map(|name| {
        let name = looks.help.of(
            code(format!("{name}=")),
            field
                .help
                .as_deref(),
        );
        lifting(name, form, row, root, looks)
    });
    let parts = form.parts(row);
    let chain = form
        .chains
        .get(&field.at)
        .filter(|chain| !chain.is_plain());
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
    let (open, lines, close) = match (chain, held) {
        (Some(chain), _) => {
            let chain = super::chain(chain, shown, &place, looks.within(&field.at));
            (None, vec![chain], None)
        }
        (None, Control::List(new)) if !parts.is_empty() => {
            let items = parts
                .iter()
                .map(|&item| {
                    let at = under(
                        root,
                        form.fields[item]
                            .at
                            .as_str(),
                    );
                    let grip = signed(Sign::Grip, false).boxed();
                    let cross =
                        signed(Sign::Cross, false).on_press(Message::Edit(Edit::Put(at, None)));
                    row![
                        lifting(grip, form, item, root, looks),
                        laid(None, form, item, root, looks),
                        cross
                    ]
                    .spacing(spacing::XXS)
                    .boxed()
                });
            let lines = items
                .chain([plus(longer(new))])
                .collect();
            (Some("["), lines, Some("]"))
        }
        (None, Control::Tuple) if !form.is_plain(row) => {
            let items = parts
                .iter()
                .map(|&item| laid(None, form, item, root, looks));
            (Some("("), items.collect(), Some(")"))
        }
        (None, Control::Object) if !parts.is_empty() => {
            let fields = parts
                .iter()
                .map(|&part| {
                    let key = form.fields[part]
                        .at
                        .keys()
                        .last();
                    laid(key.as_deref(), form, part, root, looks)
                });
            // what has no name stands in brackets
            let (open, close) = match name {
                Some(_) => (None, None),
                None => (Some("("), Some(")")),
            };
            (open, fields.collect(), close)
        }
        _ => {
            let value = match (held, shown) {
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
            return row![before, value]
                .spacing(spacing::XS)
                .align_y(Center)
                .boxed();
        }
    };
    block(
        row![
            before,
            open.map(code),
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
