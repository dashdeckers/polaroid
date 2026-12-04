//! What the canvas shows: made again from the file and the answers, and never edited.

mod places;
mod ports;
mod wires;

use iced::Rectangle;
use indexmap::IndexMap;
use polaroid_core::{Document, Fault, Node, NodeId, State};
use polaroid_edit::{List, Spot};
use polaroid_iced::Wire;
use polaroid_work::{Check, Known};

use self::places::places;
use self::ports::ports;
use self::wires::wires;
use crate::Key;
use crate::theme::tile;

/// How a node stands: not known or waiting for a wire, checked, or faulty.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    Unknown,
    Checked,
    Faulty,
}

/// One card's facts: all its view needs, so the view reads no file and asks no question.
#[derive(Clone, Debug, PartialEq)]
pub struct Card {
    pub spot: Spot,
    pub id: NodeId,
    pub block: String,
    pub bounds: Rectangle,
    pub status: Status,
    /// Why it is faulty, or what it waits for.
    pub wrong: Option<String>,
    pub inputs: usize,
    pub outputs: Vec<String>,
}

/// What the canvas shows of the file's own nodes, each a tile.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Shown {
    /// The cards in the order their nodes stand.
    pub cards: IndexMap<Key, Card>,
    pub wires: Vec<Wire<Key>>,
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
            let (inputs, outputs) = ports(node, document, known);
            let (status, wrong) = stands(node, check);
            Card {
                spot: Spot {
                    list: List::File,
                    at,
                },
                id: node.id.clone(),
                block: node.block.clone(),
                bounds: Rectangle::new(place, tile::SIZE),
                status,
                wrong,
                inputs,
                outputs,
            }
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
        Shown {
            wires: wires(nodes, &cards),
            cards,
            foot: check
                .and_then(|check| check.file.first())
                .map(Fault::to_string),
        }
    }
}

/// Returns how `node` stands by `check`, and why it is faulty or what it waits for.
fn stands(
    node: &Node,
    check: Option<&Check>,
) -> (Status, Option<String>) {
    let why = |fault: &Fault| Some(fault.why.clone());
    let found = check.and_then(|check| {
        check
            .nodes
            .get(&node.id)
    });
    match found.map(|found| &found.state) {
        Some(State::Sound) => (Status::Checked, None),
        Some(State::Faulty(fault)) => (Status::Faulty, why(fault)),
        // a node that waits for a wire is not wrong
        Some(State::Incomplete(fault)) => (Status::Unknown, why(fault)),
        None => (Status::Unknown, None),
    }
}
