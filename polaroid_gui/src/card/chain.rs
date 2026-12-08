//! The chain of an expression: a line for what it starts from and for each call, and one to add.

mod call;
mod picks;
mod state;

use iced::widget::{Text, column, container, row, text};
use iced::{Center, Element, Widget, padding};
use polaroid_chain::{called, removed};
use polaroid_core::names::{Kind, reference};
use polaroid_edit::{Edit, Place};
use polaroid_iced::theme::{control, font, size, spacing};
use polaroid_iced::{Sign, signed};
use serde_json::Value;

pub use self::state::{Chains, Message, State};
use crate::card::form::{self, slot, under};
use crate::card::{self, Looks};
use crate::{Chain, Line};

/// Returns `written` as code.
pub(crate) fn code<'a>(written: impl text::IntoFragment<'a>) -> Text<'a> {
    text(written)
        .font(font::MONO)
        .size(size::TEXT)
}

/// Returns what `line` of the expression `expr` at `place` is drawn as, without what removes it.
fn link<'a>(
    line: &'a Line,
    expr: &'a Value,
    place: &Place,
    looks: Looks<'a>,
) -> Element<'a, card::Message> {
    let (root, at) = (place.clone(), line.at.clone());
    let start = under(place, line.at.as_str());
    let named = expr
        .pointer(line.at.as_str())
        .and_then(reference)
        .filter(|named| named.kind != Kind::Hole);
    let starts = match (&line.call, named) {
        (Some(call), _) => return call::view(line, call, expr, place, looks),
        // nothing stands there yet: a function is picked to start from, or a name
        (None, _) if line.text == "_" => row![
            picks::methods(None, None, looks, move |method| {
                card::Message::Edit(Edit::Put(root.clone(), Some(called(expr, &at, method))))
            }),
            picks::names(start.clone(), looks)
        ]
        .spacing(spacing::XS)
        .boxed(),
        (None, Some(name)) => form::named(name, &start, Kind::Expression, looks),
        (None, None) => code(&line.text).boxed(),
    };
    // what a chain starts from is a slot of its own, which takes another in its place
    slot(starts, &start, Kind::Expression, looks)
}

/// Returns the chain of the expression `expr` at `place`: its lines, each after what takes it
/// out, and a line that adds a call.
pub fn chain<'a>(
    chain: &'a Chain,
    expr: &'a Value,
    place: &Place,
    looks: Looks<'a>,
) -> Element<'a, card::Message> {
    let lines = chain
        .lines
        .iter()
        .enumerate()
        .map(|(nth, line)| {
            // a call leaves what it was called on, and what a chain starts from leaves nothing
            let remove = (line.text != "_").then(|| {
                let removed = removed(looks.chain.methods, expr, &line.at);
                let remove = signed(Sign::Cross, false)
                    .on_press(card::Message::Edit(Edit::Put(place.clone(), Some(removed))));
                looks.help.of(
                    remove,
                    "Takes this out of the chain, and leaves what it was called on.",
                )
            });
            let indent = spacing::M * nth.min(1) as f32;
            row![
                container(remove).width(control::S),
                container(link(line, expr, place, looks)).padding(padding::left(indent)),
            ]
            .spacing(spacing::XXS)
            .boxed()
        });
    let add = (!expr.is_null()).then(|| {
        row![
            code("."),
            picks::add(expr, place, looks)
        ]
        .padding(padding::left(control::S + spacing::XXS + spacing::M))
        .spacing(spacing::XXS)
        .align_y(Center)
        .boxed()
    });
    column(lines.chain(add))
        .spacing(spacing::XS)
        .boxed()
}
