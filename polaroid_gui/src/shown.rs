//! What the canvas shows: made again from the file and the answers, and never edited.

mod card;
mod form;
mod places;
mod ports;
mod wires;

use indexmap::IndexMap;
use polaroid_core::{Document, Fault, FrameId};
use polaroid_edit::{List, Spot};
use polaroid_iced::Wire;
use polaroid_work::{Check, Known};

pub use self::card::{Card, Input, Output, Status};
pub use self::form::Form;
use self::places::places;
use self::wires::wires;
use crate::Key;

/// What the canvas shows of the file's own nodes, each a tile.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Shown {
    /// The cards in the order their nodes stand.
    pub cards: IndexMap<Key, Card>,
    pub wires: Vec<Wire<Key>>,
    /// Every frame the nodes give, which an input of an open card picks from.
    pub frames: Vec<FrameId>,
    /// The fault of the file as a whole, for the foot of the window.
    pub foot: Option<String>,
}

impl Shown {
    /// Returns what `document` shows, its nodes keyed by `keys`, by what the workers told so far.
    pub fn new(
        document: &Document,
        keys: &[Key],
        known: Option<&Known>,
        check: Option<&Check>,
    ) -> Shown {
        let nodes = &document.nodes;
        let card = |((at, node), place)| {
            let spot = Spot {
                list: List::File,
                at,
            };
            Card::new(spot, node, place, document, known, check)
        };
        let cards = nodes
            .iter()
            .enumerate()
            .zip(places(nodes))
            .map(card);
        let cards: IndexMap<Key, Card> = keys
            .iter()
            .copied()
            .zip(cards)
            .collect();
        let frames = cards
            .values()
            .flat_map(|card| &card.outputs)
            .map(|output| output.frame.clone());
        Shown {
            wires: wires(nodes, &cards),
            frames: frames.collect(),
            cards,
            foot: check
                .and_then(|check| check.file.first())
                .map(Fault::to_string),
        }
    }
}
