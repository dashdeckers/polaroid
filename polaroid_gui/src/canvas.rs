//! The canvas: the cards shown on a board, each ringed as its node stands, and their wires.

use iced::widget::space;
use iced::{Vector, Widget};
use polaroid_edit::{Edit, Place, Root};
use polaroid_iced::theme::Scheme;
use polaroid_iced::{Board, board, card};
use serde_json::json;

use crate::card::tile;
use crate::theme::tile::SIZE;
use crate::theme::{self};
use crate::{Key, Shown};

/// The id of the canvas's board, by which it is asked to show all its cards.
pub const BOARD: &str = "canvas";

/// Returns the board of what is `shown`, its rings in the colours of `scheme`: it tells edits.
pub fn view<'a>(
    shown: &'a Shown,
    scheme: &Scheme,
) -> Board<'a, Key, Edit> {
    // the ports of a tile are spread evenly down its edges
    let spread =
        |ports: usize| (1..=ports).map(move |port| SIZE.height * port as f32 / (ports + 1) as f32);
    let cards = shown
        .cards
        .iter()
        .map(|(key, facts)| {
            card(*key, facts.bounds)
                .inputs(spread(facts.inputs))
                .outputs(spread(facts.outputs.len()))
                .ring(theme::ring(facts.status, scheme))
        });
    let content = |key: &Key| match shown.cards.get(key) {
        Some(facts) => tile(facts),
        None => space().boxed(),
    };
    board(cards, content)
        .id(BOARD)
        .on_move(|key, by| moved(shown, key, by))
        .wires(
            shown
                .wires
                .iter()
                .cloned(),
        )
}

/// Returns the edit that puts the card of `key` where a drag `by` left it, in whole numbers.
fn moved(
    shown: &Shown,
    key: Key,
    by: Vector,
) -> Edit {
    let puts = shown
        .cards
        .get(&key)
        .into_iter()
        .flat_map(|card| {
            let at = card
                .bounds
                .position()
                + by;
            [
                ("/ui/x", at.x),
                ("/ui/y", at.y),
            ]
            .map(|(pointer, value)| {
                let place = Place {
                    root: Root::Node(card.spot.clone()),
                    at: pointer.into(),
                };
                Edit::Put(place, Some(json!(value.round() as i64)))
            })
        });
    Edit::All(puts.collect())
}
