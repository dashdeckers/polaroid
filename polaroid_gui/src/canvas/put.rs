//! The edits the canvas makes of what its board tells: a place or a size kept, an input wired.

use std::collections::BTreeSet;

use iced::{Rectangle, Vector};
use polaroid_edit::{Edit, laid};
use polaroid_iced::Wire;
use serde_json::json;

use super::Lies;
use crate::{Card, Shown};

/// Returns the edit that puts `values` at the places `at` of the node of `card`, in whole numbers.
pub fn whole(
    card: &Card,
    at: [&str; 2],
    values: [f32; 2],
) -> Edit {
    let put = |(at, value): (&str, f32)| card.put(at, Some(json!(value.round() as i64)));
    let puts = at
        .into_iter()
        .zip(values)
        .map(put);
    Edit::All(puts.collect())
}

/// Returns the edit that moves what `lies` there by `by`, and the other `selected` cards and
/// chips along with it where it is one of them.
pub fn moved(
    shown: &Shown,
    selected: &BTreeSet<Lies>,
    lies: &Lies,
    by: Vector,
) -> Edit {
    let goes = |other: &Lies| other == lies || selected.contains(lies) && selected.contains(other);
    let to = |bounds: Rectangle| bounds.position() + by;
    let cards = shown
        .cards
        .iter()
        .filter(|(key, _)| goes(&Lies::Card(**key)))
        .map(|(_, card)| {
            let at = to(card.bounds);
            whole(card, ["/ui/x", "/ui/y"], [at.x, at.y])
        });
    let chips = shown
        .chips
        .iter()
        .filter(|(name, _)| goes(&Lies::Chip((*name).clone())))
        .filter_map(|(name, chip)| {
            let at = to(chip.bounds);
            let at = (at.x.round() as i64, at.y.round() as i64);
            laid(&shown.list, name, Some(at))
        });
    Edit::All(
        cards
            .chain(chips)
            .collect(),
    )
}

/// Returns the edit that has the input where `wire` ends read the frame it starts from.
pub fn wired(
    shown: &Shown,
    wire: &Wire<Lies>,
) -> Option<Edit> {
    let ((from, output), (to, input)) = (&wire.from, &wire.to);
    // of a stack it is the card on top that is wired
    let card = |lies: &Lies| {
        shown
            .cards
            .get(&shown.top(lies.key()?))
    };
    let frame = &card(from)?
        .outputs
        .get(*output)?
        .frame;
    let to = card(to)?;
    Some(to.put(&format!("/inputs/{input}"), Some(json!(frame))))
}
