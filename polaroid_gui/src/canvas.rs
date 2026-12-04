//! The canvas: the cards shown on a board, each ringed as its node stands, and their wires.

use iced::Widget;
use iced::widget::space;
use polaroid_iced::theme::Scheme;
use polaroid_iced::{Board, board, card};

use crate::card::tile;
use crate::theme::tile::SIZE;
use crate::theme::{self};
use crate::{Key, Shown};

/// The id of the canvas's board, by which it is asked to show all its cards.
pub const BOARD: &str = "canvas";

/// Returns the board of what is `shown`, its rings in the colours of `scheme`.
pub fn view<'a, Message: 'a>(
    shown: &'a Shown,
    scheme: &Scheme,
) -> Board<'a, Key, Message> {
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
        .wires(
            shown
                .wires
                .iter()
                .cloned(),
        )
}
