//! The chain of an expression: a line for what it starts from and for each call, and one to add.

mod call;
mod picks;
mod state;
mod value;

use iced::widget::{Text, column, row, text};
use iced::{Center, Element, Widget};
use polaroid_chain::removed;
use polaroid_core::Pointer;
use polaroid_core::names::{self, Kind};
use polaroid_edit::{Edit, Place};
use polaroid_iced::theme::{control, font, size, spacing};
use polaroid_iced::{Sign, signed};
use serde_json::Value;

pub use self::state::{Chains, Message, Offers, State, Way};
pub use self::value::cross;
use crate::card::form::{self, slot, under};
use crate::card::{self, Looks};
use crate::{Chain, Line};

/// Returns `written` as code, as tall as a line of a chain, whatever else stands on the line.
pub(crate) fn code<'a>(written: impl text::IntoFragment<'a>) -> Text<'a> {
    text(written)
        .font(font::MONO)
        .size(size::TEXT)
        .height(control::S)
        .align_y(Center)
}

/// Returns `items` on one line, a comma after each but the last, as Python writes them.
fn listed<'a>(
    items: impl IntoIterator<Item = Element<'a, card::Message>>
) -> Element<'a, card::Message> {
    let mut items = items
        .into_iter()
        .peekable();
    let ended = std::iter::from_fn(|| {
        let item = items.next()?;
        Some(match items.peek() {
            Some(_) => row![item, code(",")]
                .align_y(Center)
                .boxed(),
            None => item,
        })
    });
    row(ended)
        .spacing(spacing::XS)
        .align_y(Center)
        .boxed()
}

/// Returns what `line`, which the expression `expr` at `place` starts from, is drawn as but for
/// the arguments of a function: a name as its pill.
fn link<'a>(
    line: &'a Line,
    expr: &'a Value,
    place: &Place,
    looks: Looks<'a>,
) -> Element<'a, card::Message> {
    let start = under(place, line.at.as_str());
    let kind = form::kind(line.is_expr);
    let named = expr
        .pointer(line.at.as_str())
        .and_then(names::name)
        .filter(|named| named.kind != Kind::Hole);
    match named {
        _ if line.text == "_" => picks::start(start.clone(), looks),
        Some(name) => form::named(name, &start, kind, looks),
        None => code(&line.text).boxed(),
    }
}

/// Returns the chain of the expression `expr` at `place`: its lines, each before what takes it
/// out and a plus that puts a call between it and the next, a call before the sign that lays it
/// out too, and a line that adds a call. Where the place `has_cross` of its own, that one takes
/// out a line that would leave nothing.
pub fn chain<'a>(
    chain: &'a Chain,
    expr: &'a Value,
    place: &Place,
    looks: Looks<'a>,
    has_cross: bool,
) -> Element<'a, card::Message> {
    let lines = chain
        .lines
        .iter()
        .enumerate()
        .map(|(nth, line)| {
            // a call leaves what it was called on, and what a chain starts from leaves nothing
            let ends = || {
                let removed = removed(looks.chain.methods, expr, &line.at);
                let is_kept = line.text == "_" || has_cross && removed.is_null();
                (!is_kept).then(|| {
                    let remove = signed(Sign::Cross, false)
                        .on_press(card::Message::Edit(Edit::Put(place.clone(), Some(removed))));
                    let remove = looks.help.of(
                        remove,
                        "Takes this out of the chain, and leaves what it was called on.",
                    );
                    // the plus after the last line has a line of its own
                    let is_last = nth + 1 == chain.lines.len();
                    let add = (!is_last).then(|| picks::add(expr, place, &line.at, looks));
                    row![remove, add]
                        .spacing(spacing::XXS)
                        .align_y(Center)
                        .boxed()
                })
            };
            let drawn = match &line.call {
                Some(call) => call::view(line, call, expr, place, looks, &ends),
                None => row![
                    link(line, expr, place, looks),
                    ends()
                ]
                .spacing(spacing::XXS)
                .align_y(Center)
                .boxed(),
            };
            let start = under(place, line.at.as_str());
            // a longer chain starts from a slot of its own, which takes another in its place
            match nth == 0 && start != *place {
                true => slot(drawn, &start, form::kind(line.is_expr), looks),
                false => drawn,
            }
        });
    let add = (!expr.is_null()).then(|| {
        row![
            code("."),
            picks::add(expr, place, &Pointer::from(""), looks)
        ]
        .align_y(Center)
        .boxed()
    });
    column(lines.chain(add)).boxed()
}
