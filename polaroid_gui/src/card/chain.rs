//! The chain of an expression: a line for what it starts from and for each call, and one to add.

mod call;
mod picks;
mod state;
mod value;

use iced::widget::{Button, Text, button, column, container, row, text};
use iced::{Center, Element, Widget, padding};
use polaroid_chain::{called, is_bare, literal_of, removed};
use polaroid_core::names::{self, Kind};
use polaroid_edit::{Edit, Place};
use polaroid_iced::theme::field::CODE;
use polaroid_iced::theme::{self, font, size, spacing};
use polaroid_iced::{Sign, signed};
use serde_json::{Value, json};

pub use self::state::{Chains, Message, Offers, State, Way};
pub use self::value::cross;
use crate::card::form::{self, slot, under};
use crate::card::{self, Looks};
use crate::{Chain, Line};

/// Returns `written` as code.
pub(crate) fn code<'a>(written: impl text::IntoFragment<'a>) -> Text<'a> {
    text(written)
        .font(font::MONO)
        .size(size::TEXT)
}

/// Returns a plus that is pressed to add what comes next: a call, an item, what a place starts as.
fn plus<'a>() -> Button<'a, card::Message, Text<'a>> {
    button(text("+").size(size::NOTE))
        .padding(CODE)
        .style(theme::button::icon)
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
/// the arguments of a function: a name as its pill. Alone, what it starts from is what the slot
/// of its place holds.
fn link<'a>(
    line: &'a Line,
    expr: &'a Value,
    place: &Place,
    looks: Looks<'a>,
) -> Element<'a, card::Message> {
    let (root, at) = (place.clone(), line.at.clone());
    let start = under(place, line.at.as_str());
    let kind = form::kind(line.is_expr);
    let named = expr
        .pointer(line.at.as_str())
        .and_then(names::name)
        .filter(|named| named.kind != Kind::Hole);
    let starts = match named {
        // nothing stands there yet: a function is picked to start from, or a name
        _ if line.text == "_" => row![
            picks::methods("pl.…", None, false, looks, move |method| {
                card::Message::Edit(Edit::Put(root.clone(), Some(called(expr, &at, method))))
            })
            .reads({
                let start = start.clone();
                // a literal is written where a chain starts as Python writes it, with no `pl.lit`
                move |typed| {
                    let literal = json!({ "Literal": literal_of(typed) });
                    let written = polaroid_chain::text(looks.chain.methods, &literal);
                    let put = Edit::Put(start.clone(), Some(literal));
                    (!typed.is_empty() && !is_bare(typed))
                        .then_some((written, card::Message::Edit(put)))
                }
            }),
            picks::names(start.clone(), looks)
        ]
        .spacing(spacing::XS)
        .boxed(),
        Some(name) => form::named(name, &start, kind, looks),
        None => code(&line.text).boxed(),
    };
    // what a longer chain starts from is a slot of its own, which takes another in its place
    match start == *place {
        true => starts,
        false => slot(starts, &start, kind, looks),
    }
}

/// Returns the chain of the expression `expr` at `place`: its lines, each before what takes it
/// out, a call before the sign that lays it out too, and a line that adds a call. Where the
/// place `has_cross` of its own, that one takes out a line that would leave nothing.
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
            let remove = || {
                let removed = removed(looks.chain.methods, expr, &line.at);
                let is_kept = line.text == "_" || has_cross && removed.is_null();
                (!is_kept).then(|| {
                    let remove = signed(Sign::Cross, false)
                        .on_press(card::Message::Edit(Edit::Put(place.clone(), Some(removed))));
                    looks.help.of(
                        remove,
                        "Takes this out of the chain, and leaves what it was called on.",
                    )
                })
            };
            let drawn = match &line.call {
                Some(call) => call::view(line, call, expr, place, looks, &remove),
                None => row![
                    link(line, expr, place, looks),
                    remove()
                ]
                .spacing(spacing::XXS)
                .align_y(Center)
                .boxed(),
            };
            let indent = spacing::M * nth.min(1) as f32;
            container(drawn)
                .padding(padding::left(indent))
                .boxed()
        });
    let add = (!expr.is_null()).then(|| {
        row![
            code("."),
            picks::add(expr, place, looks)
        ]
        .padding(padding::left(spacing::M))
        .align_y(Center)
        .boxed()
    });
    column(lines.chain(add)).boxed()
}
