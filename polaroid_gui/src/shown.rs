//! What the canvas shows: made again from the file and the answers, and never edited.

mod card;
mod chain;
mod chip;
mod form;
mod marks;
mod places;
mod ports;
mod stands;
mod table;
mod wires;

use indexmap::IndexMap;
use polaroid_core::{Document, Fault, FrameId, Name};
use polaroid_edit::{List, Spot};
use polaroid_iced::Wire;

pub use self::card::{Card, Input, Output};
pub use self::chain::{Arg, Call, Chain, Line};
pub use self::chip::Chip;
pub use self::form::Form;
use self::places::places;
pub use self::stands::Status;
pub use self::table::Table;
use self::wires::wires;
use crate::{Key, Told};

/// What the canvas shows of the file's own nodes, each a tile.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Shown {
    /// The cards in the order their nodes stand.
    pub cards: IndexMap<Key, Card>,
    pub wires: Vec<Wire<Key>>,
    /// The expressions and values the file places among the cards.
    pub chips: IndexMap<Name, Chip>,
    /// Every frame the nodes give, which an input of an open card picks from.
    pub frames: Vec<FrameId>,
    /// The form of each value of the file, which its entry of the sidebar shows laid open.
    pub values: IndexMap<Name, Form>,
    /// The chain of each expression of the file, for its entry likewise.
    pub expressions: IndexMap<Name, Form>,
    /// Why the writers of the newest Run did not write, or the fault of the file as a whole.
    pub foot: Option<String>,
}

impl Shown {
    /// Returns what `document` shows at `revision`, its nodes keyed by `keys`, by what was `told`.
    pub fn new(
        document: &Document,
        keys: &[Key],
        told: &Told,
        revision: u64,
    ) -> Shown {
        let nodes = &document.nodes;
        let card = |((at, node), place)| {
            let spot = Spot {
                list: List::File,
                at,
            };
            Card::new(spot, node, place, document, told, revision)
        };
        let cards = nodes
            .iter()
            .enumerate()
            .zip(places(nodes))
            .map(card);
        // each card with the tags it has through the names its node uses
        let cards = cards
            .zip(marks::through(document))
            .map(|(card, through)| Card { through, ..card });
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
            chips: chip::chips(document, &told.methods),
            values: document
                .values
                .iter()
                .map(|(name, value)| (name.clone(), Form::any(&told.methods, value)))
                .collect(),
            expressions: document
                .expressions
                .iter()
                .map(|(name, expr)| (name.clone(), Form::chained(&told.methods, expr)))
                .collect(),
            cards,
            foot: wrong(told, revision),
        }
    }
}

/// Returns what is wrong with the file as a whole at `revision`, for the foot of the window.
fn wrong(
    told: &Told,
    revision: u64,
) -> Option<String> {
    let unwritten = told
        .collected
        .as_ref()
        .filter(|collected| collected.revision == revision)
        .and_then(|collected| {
            collected
                .written
                .as_ref()
                .err()
        });
    let refused = told
        .check
        .as_ref()
        .and_then(|check| check.file.first());
    unwritten
        .or(refused)
        .map(Fault::to_string)
}
