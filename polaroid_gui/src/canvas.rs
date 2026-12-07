//! The canvas: the cards shown on a board, each ringed as its node stands, and their wires.

use iced::widget::space;
use iced::{Vector, Widget};
use polaroid_edit::Edit;
use polaroid_iced::theme::Scheme;
use polaroid_iced::{Board, Help, Wire, board, card};
use serde_json::{Value, json};

use crate::card::{self, Typing};
use crate::tags::Tags;
use crate::theme::card::LEAST;
use crate::theme::tile::SIZE;
use crate::theme::{self};
use crate::{Card, Key, Message, Shown, glass};

/// The id of the canvas's board, by which it is asked to show all its cards.
pub const BOARD: &str = "canvas";

/// Returns the board of what is `shown`, its rings in the colours of `scheme`, with what is typed.
pub fn view<'a>(
    shown: &'a Shown,
    typing: &'a Option<Typing>,
    tags: Tags<'a>,
    glass: &'a glass::State,
    chain: &'a card::chain::State,
    scheme: &Scheme,
    help: Help,
) -> Board<'a, Key, Message> {
    // the ports of a card are spread evenly down the edges of its tile, open or not
    let spread =
        |ports: usize| (1..=ports).map(move |port| SIZE.height * port as f32 / (ports + 1) as f32);
    let cards = shown
        .cards
        .iter()
        .map(|(key, facts)| {
            let card = card(*key, facts.bounds)
                .inputs(spread(facts.inputs.len()))
                .outputs(spread(facts.outputs.len()))
                .ring(theme::ring(facts.status, scheme))
                .marks(glass.rings(facts, tags.document));
            match facts.is_open {
                true => card.resizable(LEAST),
                false => card,
            }
        });
    let content = move |key: &Key| {
        let key = *key;
        let typed = typing
            .as_ref()
            .filter(|typing| typing.key == key);
        match shown
            .cards
            .get(&key)
        {
            Some(facts) => card::view(facts, typed, &shown.frames, tags, chain, help)
                .map(move |message| Message::Card(key, message))
                .boxed(),
            None => space().boxed(),
        }
    };
    // a card that is gone by the time the board tells of it changes nothing
    let nothing = || Edit::All(Vec::new());
    let of = move |key: Key, edit: &dyn Fn(&Card) -> Edit| {
        let edit = shown
            .cards
            .get(&key)
            .map_or_else(nothing, edit);
        Message::Edit(edit)
    };
    let moved = move |card: &Card, by: Vector| {
        let at = card
            .bounds
            .position()
            + by;
        whole(card, ["/ui/x", "/ui/y"], [at.x, at.y])
    };
    board(cards, content)
        .id(BOARD)
        .on_move(move |key, by| of(key, &|card| moved(card, by)))
        .on_resize(move |key, size| {
            of(key, &|card| {
                whole(card, ["/ui/w", "/ui/h"], [size.width, size.height])
            })
        })
        .on_double_press(move |key| of(key, &|card| card.set("/ui/open", !card.is_open)))
        .on_wire(move |wire| Message::Edit(wired(shown, &wire).unwrap_or_else(nothing)))
        .on_unwire(move |key, input| {
            of(key, &|card| {
                card.put(&format!("/inputs/{input}"), Some(Value::Null))
            })
        })
        .wires(
            shown
                .wires
                .iter()
                .cloned(),
        )
}

/// Returns the edit that puts `values` at the places `at` of the node of `card`, in whole numbers.
fn whole(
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

/// Returns the edit that has the input where `wire` ends read the frame it starts from.
fn wired(
    shown: &Shown,
    wire: &Wire<Key>,
) -> Option<Edit> {
    let ((from, output), (to, input)) = (&wire.from, &wire.to);
    let frame = &shown
        .cards
        .get(from)?
        .outputs
        .get(*output)?
        .frame;
    let to = shown
        .cards
        .get(to)?;
    Some(to.put(&format!("/inputs/{input}"), Some(json!(frame))))
}
