//! A value of a call as code: a text in quotes, a number, `True` or `False`, one of a few
//! words, a list in brackets, an object as its fields after their names, and `None` where
//! nothing is held.

use std::fmt;

use iced::widget::{column, container, row, space};
use iced::{Center, Element, Widget, padding};
use polaroid_chain::{is_bare, literal_of, tag};
use polaroid_core::names::{self, Kind};
use polaroid_edit::{Edit, Place};
use polaroid_form::{Choice, Control, Field, Number, any};
use polaroid_iced::theme::{control, spacing};
use polaroid_iced::{Sign, fitted, grip, signed, typed_pick, word};
use serde_json::{Value, json};

use super::{call, code, link, listed, plus};
use crate::card::Message;
use crate::card::form::{
    self,
    Looks,
    control,
    handle,
    is_slot,
    kind,
    numeral,
    offered,
    said,
    shown,
    slot,
    typed,
    typed_as,
    under,
};
use crate::{Chain, Part};

/// The tag of a variant as its pick offers it: as Python writes it.
#[derive(Clone, PartialEq)]
struct Tag(String);

impl fmt::Display for Tag {
    fn fmt(
        &self,
        f: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        f.write_str(tag(&self.0).0)
    }
}

/// What a value is drawn as: what opens it, its parts, and what closes it. The parts stand on
/// the line of what opens them, a comma between them, or where it `is_block` each on a line
/// of its own, one step in.
struct Shape<'a> {
    open: Option<Element<'a, Message>>,
    parts: Vec<Element<'a, Message>>,
    close: String,
    is_block: bool,
}

/// Returns the field of the plain literal at `place`, which reads `typed` as Python writes it,
/// a text in quotes that are no part of the field.
pub fn literal<'a>(
    typed_in: &'a str,
    place: &Place,
    looks: Looks<'a>,
) -> Element<'a, Message> {
    let place = under(place, "/Literal");
    let shown = match looks.typed {
        Some((at, typed)) if *at == place.at => typed,
        _ => typed_in,
    };
    // what reads as the very text it shows is a text with no quotes of its own
    let quote = match is_bare(shown) {
        true => "\"",
        false => "",
    };
    row![
        code(quote),
        typed("None", typed_in, &place, looks, literal_of),
        code(quote)
    ]
    .align_y(Center)
    .boxed()
}

/// Returns a cross that puts `value` at `place`: nothing takes out what is there.
pub fn cross<'a>(
    place: Place,
    value: Option<Value>,
) -> Element<'a, Message> {
    signed(Sign::Cross, false)
        .on_press(Message::Edit(Edit::Put(place, value)))
        .boxed()
}

/// Returns the pick of the kind that `field`, which lies at `place`, holds, where it takes any
/// of several: a kind that is picked puts what it starts from.
fn kinded<'a>(
    field: &'a Field,
    place: &Place,
) -> Option<Element<'a, Message>> {
    let Control::Kind(kinds, held) = &field.control else {
        return None;
    };
    let held = held
        .as_ref()
        .and_then(|(nth, _)| kinds.get(*nth))
        .map(|kind| kind.label.clone());
    let offered: Vec<_> = kinds
        .iter()
        .map(|kind| kind.label.clone())
        .collect();
    let place = place.clone();
    let on_pick = move |picked: String| {
        let starts = kinds
            .iter()
            .find(|kind| kind.label == picked)
            .map(|kind| kind.value.clone());
        Message::Edit(Edit::Put(place.clone(), starts))
    };
    Some(typed_pick("None", held.as_ref(), offered, on_pick).boxed())
}

/// Returns the single value of `part`, which lies at `place`, as code. What has no drawing as
/// code is the card's control.
fn single<'a>(
    part: Part<'a>,
    place: Place,
    looks: Looks<'a>,
) -> Element<'a, Message> {
    let field = part.field;
    let (shown, tone) = shown(part.form, field);
    // where anything may stand, what is no list and no object is typed, before what it was read as
    if field.is_any && !shown.is_array() && !shown.is_object() {
        return row![
            typed("value", &any::written(shown), &place, looks, any::read),
            form::tag(shown, &place, looks)
        ]
        .spacing(spacing::XXS)
        .align_y(Center)
        .boxed();
    }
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
    match part.holds() {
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
            let read = numeral(number, field.may_be_null);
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
            typed_pick("None", held.as_ref(), offered, on_pick).boxed()
        }
        Control::Variant(choices) => {
            let (held, offered, on_pick) = offered(choices, shown, put);
            let offered: Vec<_> = offered
                .into_iter()
                .map(Tag)
                .collect();
            let held = held.map(Tag);
            typed_pick("None", held.as_ref(), offered, move |Tag(picked)| {
                on_pick(picked)
            })
            .boxed()
        }
        // what holds no kind yet is the pick of its kind alone
        Control::Kind(..) => space().boxed(),
        _ => control(part.form, field, place, looks, false),
    }
}

/// Checks whether `held` is drawn as a pill, which lifts itself.
pub fn is_pill(held: &Value) -> bool {
    let named = names::name(held).map(|named| named.kind);
    matches!(named, Some(Kind::Expression | Kind::Value))
}

/// Returns the grip that lifts what `part`, which lies at `place`, holds, where it
/// `is_gripped`: none where that is nothing or no single value.
fn lift<'a>(
    is_gripped: bool,
    part: Part<'a>,
    place: &Place,
    looks: Looks<'a>,
) -> Option<Element<'a, Message>> {
    let field = part.field;
    part.form
        .args
        .pointer(field.at.as_str())
        .filter(|held| is_gripped && !held.is_null() && is_slot(part.holds()))
        .filter(|held| !is_pill(held))
        .map(|held| {
            let (kind, said) = (kind(field.is_expr), said(held, field.is_expr, looks));
            handle(grip().boxed(), place, kind, part.called(), said).boxed()
        })
}

/// Returns the one value of `part`, which lies under `root`, in its slot: a chain as its one
/// line, and anything else as `single` has it. Where it `is_gripped`, the grip that lifts it
/// stands close before it in the slot, so that what is let go on the grip is let go on it.
fn slotted<'a>(
    part: Part<'a>,
    root: &Place,
    looks: Looks<'a>,
    is_gripped: bool,
) -> Element<'a, Message> {
    let field = part.field;
    let place = under(root, field.at.as_str());
    let (shown, _) = shown(part.form, field);
    let line = part
        .chain()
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
        (None, Some(line)) => {
            let looks = looks.within(&field.at);
            match &line.call {
                Some(call) => call::on_line(line, call, shown, &place, looks),
                None => link(line, shown, &place, looks),
            }
        }
        (None, None) => single(part, place.clone(), looks),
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
        .of(drawn, says);
    let grip = lift(is_gripped, part, &place, looks)
        .map(|grip| container(grip).padding(padding::right(spacing::XXS)));
    // the grip has its place also where there is none, as a field moved in the tree is a new one
    let gripped = row![container(grip), drawn].align_y(Center);
    slot(gripped.boxed(), &place, kind(field.is_expr), looks)
}

/// Returns `part`, which lies under `root`, after its `name`, as an argument of a call, a
/// field of an object and an entry of a map are: the name says what the part is for, and
/// what the part holds is lifted by its grip.
pub fn named<'a>(
    name: String,
    part: Part<'a>,
    root: &Place,
    looks: Looks<'a>,
    is_laid: bool,
) -> Element<'a, Message> {
    let says = part
        .field
        .help
        .as_deref();
    let name = looks
        .help
        .of(code(name), says);
    drawn(Some(name), true, part, root, looks, is_laid)
}

/// Returns `item` before the cross that takes `part`, which lies under `root`, out of the
/// list or the map it is in, where the file has it.
fn taken<'a>(
    item: Element<'a, Message>,
    part: Part<'a>,
    root: &Place,
) -> Element<'a, Message> {
    let at = part
        .field
        .at
        .as_str();
    let held = part
        .form
        .args
        .pointer(at);
    row![
        item,
        held.map(|_| cross(under(root, at), None))
    ]
    .spacing(spacing::XXS)
    .boxed()
}

/// Returns a pick for each of the several values that `held` has of the few `choices`, in
/// the list at `place`: what is picked is put in the place of what was held, and where the
/// list `is_laid` the cross after a pick takes it out.
fn picks<'a>(
    choices: &'a [Choice],
    held: &[Value],
    place: &Place,
    is_laid: bool,
) -> Vec<Element<'a, Message>> {
    let pick = |(nth, value): (usize, &Value)| {
        let at = under(place, &format!("/{nth}"));
        let put = {
            let at = at.clone();
            move |value: Value| Edit::Put(at.clone(), Some(value))
        };
        let (picked, offered, on_pick) = offered(choices, value, put);
        let pick = typed_pick("None", picked.as_ref(), offered, on_pick);
        row![
            pick,
            is_laid.then(|| cross(at, None))
        ]
        .spacing(spacing::XXS)
        .align_y(Center)
        .boxed()
    };
    held.iter()
        .enumerate()
        .map(pick)
        .collect()
}

/// Returns what `part`, which lies under `root`, is drawn as. A single value is its slot. A
/// list, several of a few values, a tuple and a map stand between their brackets, an object
/// is its fields after their names, in brackets where it `is_bare`, a variant is its tag
/// before what it holds, and what holds nothing and is no single value reads `None`. Where
/// it `is_laid`, what is more than a line is a block, a chain as its lines, and a list ends
/// in a plus that adds an item, as what holds nothing ends in one that starts it. Where it
/// `is_gripped`, its slot has the grip that lifts it.
fn shape<'a>(
    part: Part<'a>,
    root: &Place,
    looks: Looks<'a>,
    is_laid: bool,
    is_bare: bool,
    is_gripped: bool,
) -> Shape<'a> {
    let Part { form, field, .. } = part;
    let place = under(root, field.at.as_str());
    let (shown, _) = shown(form, field);
    let within = looks.within(&field.at);
    let parts = part.parts();
    // a call that is alone stands on the line of its argument until the argument is laid out
    let chain = part
        .chain()
        .filter(|chain| {
            let chosen = chain
                .alone()
                .filter(|call| call.folds())
                .and_then(|_| within.chain.laid());
            is_laid && chosen.unwrap_or(!chain.is_plain())
        });
    let held = shown
        .as_array()
        .map_or(&[][..], Vec::as_slice);
    let text = |written| Some(code(written).boxed());
    // the list is put whole, so one that stands by its default is written with what is added
    let longer = |new: &Value| {
        let longer = held
            .iter()
            .chain([new]);
        Value::from_iter(longer.cloned())
    };
    let adds = |new: Value| {
        let plus = plus().on_press(Message::Edit(Edit::Put(place.clone(), Some(new))));
        is_laid.then(|| plus.boxed())
    };
    let (open, parts, close, is_block) = match (chain, part.holds(), &parts[..]) {
        (Some(chain), ..) => {
            let chain = super::chain(chain, shown, &place, within, form.has_cross(field))
                .map(call::chosen(within.chain.way))
                .boxed();
            (None, vec![chain], String::new(), true)
        }
        (None, Control::List(_) | Control::Tuple | Control::Object, _) if shown.is_null() => {
            let starts = adds(field.start.clone());
            (text("None"), Vec::from_iter(starts), String::new(), false)
        }
        (None, Control::List(new), items) => {
            let is_block = is_laid && !items.is_empty();
            let items = items
                .iter()
                .map(|&item| match is_laid {
                    true => taken(drawn(None, true, item, root, looks, true), item, root),
                    false => drawn(None, false, item, root, looks, false),
                });
            let items = items.chain(adds(longer(new)));
            (text("["), items.collect(), "]".into(), is_block)
        }
        (None, Control::Ticks(choices), _) => {
            let new = choices
                .iter()
                .map(|choice| &choice.value)
                .find(|value| !held.contains(value));
            let mut picks = picks(choices, held, &place, is_laid);
            picks.extend(new.and_then(|new| adds(longer(new))));
            (text("["), picks, "]".into(), is_laid && !held.is_empty())
        }
        (None, Control::Tuple, items) => {
            let is_block = is_laid && !part.is_plain();
            let items = items
                .iter()
                .map(|&item| drawn(None, false, item, root, looks, is_block));
            (text("("), items.collect(), ")".into(), is_block)
        }
        // an object of the one field `inner` is what Polars wraps a value in, and reads as it
        (None, Control::Object, &[inner]) if inner.key() == "inner" => {
            return shape(inner, root, looks, is_laid, is_bare, is_gripped);
        }
        (None, Control::Object, fields) => {
            let is_block = is_laid && !fields.is_empty();
            let (open, close) = match is_bare && is_block {
                true => (text("("), ")"),
                false => (None, ""),
            };
            let fields = fields
                .iter()
                .map(|&item| named(format!("{}=", item.key()), item, root, looks, is_laid));
            (open, fields.collect(), close.into(), is_block)
        }
        (None, Control::Map(_), entries) => {
            // a key is in quotes before a colon, as Python writes a dict
            let is_block = is_laid && !entries.is_empty();
            let entries = entries
                .iter()
                .map(|&item| {
                    let key = format!("\"{}\":", item.key());
                    taken(named(key, item, root, looks, is_laid), item, root)
                });
            (text("{"), entries.collect(), "}".into(), is_block)
        }
        (None, Control::Variant(_), &[held]) => {
            let key = held.key();
            let (_, open, close) = match held.holds() {
                // a tuple has the brackets of its own
                Control::Tuple => ("", "", ""),
                _ => tag(&key),
            };
            let inner = shape(held, root, looks, is_laid, false, false);
            let open = row![
                slotted(part, root, looks, is_gripped),
                code(open),
                inner.open
            ]
            .align_y(Center)
            .boxed();
            let close = format!("{}{close}", inner.close);
            (Some(open), inner.parts, close, inner.is_block)
        }
        _ => (
            Some(slotted(part, root, looks, is_gripped)),
            Vec::new(),
            String::new(),
            false,
        ),
    };
    // the pick of its kind stands before what takes any of several
    let open = match (kinded(field, &place), open) {
        (Some(kind), open) => Some(
            row![kind, open]
                .spacing(spacing::XS)
                .align_y(Center)
                .boxed(),
        ),
        (None, open) => open,
    };
    Shape {
        open,
        parts,
        close,
        is_block,
    }
}

/// Returns `part`, which lies under `root`, as code after what stands `before` it: on that
/// line, or where it `is_laid` and is more than a line, its parts one step in under it. Where
/// it `is_gripped` and is a slot that holds something, the grip that lifts that stands close
/// before it, in its slot. What may hold nothing and holds something ends in the cross that
/// puts nothing, and a call that is alone, itself or in a variant, has the sign that lays it out
/// as a chain or folds it.
pub fn drawn<'a>(
    before: Option<Element<'a, Message>>,
    is_gripped: bool,
    part: Part<'a>,
    root: &Place,
    looks: Looks<'a>,
    is_laid: bool,
) -> Element<'a, Message> {
    let field = part.field;
    let place = under(root, field.at.as_str());
    let shape = shape(part, root, looks, is_laid, before.is_none(), is_gripped);
    let (shown, _) = shown(part.form, field);
    let chain = part.chain();
    // the line of a chain has a cross of its own
    let cleared = field.may_be_null && !shown.is_null() && (shape.is_block || chain.is_none());
    let clear = cleared.then(|| cross(place.clone(), Some(Value::Null)));
    // a call that a variant holds has its sign on the line of the variant
    let mut held = part;
    while let (Control::Variant(_), &[inner]) = (held.holds(), &held.parts()[..]) {
        held = inner;
    }
    let says = (
        "Folds it onto one line.",
        "Lays it out as a chain: its line over the plus that adds a call.",
    );
    let lay = held
        .chain()
        .and_then(Chain::alone)
        .filter(|call| is_laid && call.folds())
        .map(|_| call::sign(shape.is_block, looks.within(&held.field.at), says));
    // a chain has no line to open on, so its grip stands before its first line, as tall as it
    let Some(open) = shape.open else {
        let grip =
            lift(is_gripped, part, &place, looks).map(|grip| container(grip).center_y(control::S));
        let chain = row![grip, column(shape.parts)]
            .spacing(spacing::XXS)
            .boxed();
        // let go on its own lines it goes back, as it does on its slot where it is on one line
        let chain = match looks
            .carry
            .is_from(&place)
        {
            true => slot(chain, &place, kind(field.is_expr), looks),
            false => chain,
        };
        return match before {
            Some(before) => {
                let head = row![before, lay, clear]
                    .spacing(spacing::XS)
                    .align_y(Center);
                block(head.boxed(), vec![chain], "")
            }
            None => row![chain, lay]
                .spacing(spacing::XXS)
                .boxed(),
        };
    };
    if shape.is_block {
        let head = row![before, open, lay, clear]
            .spacing(spacing::XS)
            .align_y(Center);
        return block(head.boxed(), shape.parts, &shape.close);
    }
    let value = row![
        open,
        listed(shape.parts),
        code(shape.close),
        clear
    ]
    .align_y(Center);
    row![before, value, lay]
        .spacing(spacing::XS)
        .align_y(Center)
        .boxed()
}

/// Returns `head` over `lines` one step in, and under them what closes them, if anything.
pub fn block<'a>(
    head: Element<'a, Message>,
    lines: Vec<Element<'a, Message>>,
    close: &str,
) -> Element<'a, Message> {
    column![
        head,
        container(column(lines).spacing(spacing::XXS)).padding(padding::left(spacing::M)),
        (!close.is_empty()).then(|| code(close.to_owned()))
    ]
    .spacing(spacing::XXS)
    .boxed()
}
