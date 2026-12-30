//! What the canvas shows: made again from the file and the answers, and never edited.

mod canvas;
mod card;
mod chain;
mod chip;
mod fold;
mod form;
mod gallery;
mod icon;
mod marks;
mod places;
mod ports;
mod sheet;
mod stacks;
mod stands;
mod table;
mod wires;

use std::collections::{HashMap, HashSet};
use std::iter;

use indexmap::IndexMap;
use polaroid_core::{Document, Fault, FrameId, Name, Node, NodeId};
use polaroid_edit::{Edit, List, Place, Root, Spot};
use polaroid_iced::Wire;
use polaroid_work::Extent;
use polars::VERSION;

pub use self::canvas::{Canvas, node, paths};
pub use self::card::{Card, Socket};
pub use self::chain::{Arg, Call, Chain, Line};
pub use self::chip::Chip;
pub use self::fold::{Fold, Folds, Listed, Of, Turn};
pub use self::form::{Form, Part};
pub use self::gallery::{Gallery, Pointed};
use self::places::places;
pub(crate) use self::places::{aside, placed, said, settled};
pub use self::ports::{Input, Output};
pub use self::sheet::Sheet;
use self::stacks::{kinds, stacks};
pub use self::stands::Status;
pub use self::table::Table;
use self::wires::wires;
use crate::{Key, Keys, Told};

/// What a person chose in the window that decides what is shown, and that the file does not
/// keep.
#[derive(Clone, Debug, Default)]
pub struct Chosen {
    /// What the canvas shows: the file, or a group.
    pub canvas: Canvas,
    /// The frames kept inside group cards, which the file cannot keep, as `Keys::tick` gives them.
    pub ticked: HashSet<(Vec<Key>, String)>,
    /// The cards brought to the top of their stacks, the last of them last.
    pub raised: Vec<Key>,
    /// The row whose picture the gallery of each frame shows: the first where it has none.
    pub rows: HashMap<FrameId, usize>,
    /// The frame of the gallery that goes through its rows by itself.
    pub playing: Option<FrameId>,
    /// The part of its figure that the gallery of each frame shows: the whole where it has
    /// none.
    pub views: HashMap<FrameId, Extent>,
    /// The cursor over the figure of a gallery.
    pub pointed: Option<Pointed>,
    /// What was chosen of the lines of the forms of cards: folded, or shown whole.
    pub folds: Folds,
    /// Whether the window is dark, which the sheet of a note is set for.
    pub is_dark: bool,
    /// Whether the mode is Live, in which nothing is faded: what is newer is on its way.
    pub is_live: bool,
}

/// What the cards of a canvas are made from, beside their nodes.
#[derive(Clone, Copy)]
struct Given<'a> {
    document: &'a Document,
    chosen: &'a Chosen,
    keys: &'a Keys,
    /// The nodes of the canvas.
    nodes: &'a [Node],
    told: &'a Told,
    revision: u64,
    /// The paths of the nodes that ran for the file as it stands.
    ran: &'a HashSet<NodeId>,
    stopped: &'a HashMap<NodeId, NodeId>,
}

/// What the canvas shows of the nodes of one list, each a card.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Shown {
    /// The list whose nodes are shown: the file's own, or a group's.
    pub list: List,
    /// The cards in the order their nodes stand.
    pub cards: IndexMap<Key, Card>,
    /// The stacks, each by the first of its cards, which is the card the board knows it by:
    /// its cards from the one on top on.
    pub stacks: IndexMap<Key, Vec<Key>>,
    pub wires: Vec<Wire<Key>>,
    /// The expressions and values the file places among the cards.
    pub chips: IndexMap<Name, Chip>,
    /// The paths of the nodes a Run leaves out, each with that of the stop that leaves it out.
    pub stopped: HashMap<NodeId, NodeId>,
    /// Every frame the nodes give, which an input of an open card picks from.
    pub frames: Vec<FrameId>,
    /// The form of each value of the file, which its entry of the sidebar shows laid open.
    pub values: IndexMap<Name, Form>,
    /// The chain of each expression of the file, for its entry likewise.
    pub expressions: IndexMap<Name, Form>,
    /// Why the writers of the newest Run did not write, or the fault for which none does.
    pub foot: Option<String>,
    /// What a press at the foot does to a file refused as a whole, and the edit that does it.
    pub mend: Option<(String, Edit)>,
}

impl Shown {
    /// Returns what the canvas that was `chosen` shows of `document` at `revision`, its nodes
    /// keyed by `keys`, by what was `told`.
    pub fn new(
        document: &Document,
        chosen: &Chosen,
        keys: &Keys,
        told: &Told,
        revision: u64,
    ) -> Shown {
        Shown::default().after(document, chosen, keys, told, revision)
    }

    /// Returns what is shown after it, as `new` does, by the same blocks and kernels: the form
    /// of a card is kept while its args and the expressions of the file still stand.
    pub fn after(
        self,
        document: &Document,
        chosen: &Chosen,
        keys: &Keys,
        told: &Told,
        revision: u64,
    ) -> Shown {
        let known = told.known.as_ref();
        let (list, nodes) = chosen
            .canvas
            .nodes(document, known)
            .unwrap_or_default();
        let ran = told.ran(revision);
        let stopped = stopped(document, told);
        let given = Given {
            document,
            chosen,
            keys,
            nodes,
            told,
            revision,
            ran: &ran,
            stopped: &stopped,
        };
        // the cards of another list hand nothing on, and a call shows what its function's body has
        let expressions = self
            .expressions
            .iter()
            .map(|(name, form)| (name, &form.args));
        let is_kept = self.list == list && expressions.eq(&document.expressions);
        let mut before: Vec<Option<Card>> = match is_kept {
            true => self
                .cards
                .into_values()
                .map(Some)
                .collect(),
            false => Vec::new(),
        };
        let card = |((at, node), place)| {
            let spot = Spot {
                list: list.clone(),
                at,
            };
            let before = before
                .get_mut(at)
                .and_then(Option::take);
            Card::new(spot, node, place, &given, before)
        };
        let cards = nodes
            .iter()
            .enumerate()
            .zip(places(nodes))
            .map(card);
        let cards = cards
            .zip(marks::through(document, &list, nodes.len()))
            .zip(kinds(nodes))
            .zip(keys.of(&list))
            .map(|(((card, through), kind), key)| {
                let form = card
                    .form
                    .folded(&chosen.folds, *key);
                let card = Card {
                    through,
                    kind,
                    form,
                    ..card
                };
                (*key, card)
            });
        let mut cards: IndexMap<Key, Card> = cards.collect();
        let stacks = stacks(&cards, &chosen.raised);
        for stack in stacks.values() {
            for key in stack {
                if let Some(card) = cards.get_mut(key) {
                    card.stack = stack.len();
                }
            }
        }
        let frames = cards
            .values()
            .flat_map(|card| &card.outputs)
            .map(|output| output.frame.clone());
        Shown {
            wires: wires(nodes, &cards),
            frames: frames.collect(),
            // the chips lie among the file's own cards
            chips: match list {
                List::File => chip::chips(document, &told.methods),
                _ => IndexMap::new(),
            },
            values: document
                .values
                .iter()
                .map(|(name, value)| (name.clone(), Form::any(document, &told.methods, value)))
                .collect(),
            expressions: document
                .expressions
                .iter()
                .map(|(name, expr)| (name.clone(), Form::chained(document, &told.methods, expr)))
                .collect(),
            cards,
            stacks,
            stopped,
            list,
            foot: wrong(told, revision),
            mend: match document.polars == VERSION {
                true => document
                    .keep
                    .iter()
                    .find(|frame| {
                        document
                            .nodes
                            .iter()
                            .all(|node| node.id != frame.node)
                    })
                    .map(|frame| {
                        let edit = Edit::Keep(frame.clone(), false);
                        (format!("Let go of {frame}"), edit)
                    }),
                false => {
                    let place = Place {
                        root: Root::File,
                        at: "/polars".into(),
                    };
                    let edit = Edit::Put(place, Some(VERSION.into()));
                    Some((format!("Take it for Polars {VERSION}"), edit))
                }
            },
        }
    }

    /// Checks whether a stop leaves `frame` out of a Run: its node, or the `output` of a group
    /// that gives it.
    pub fn leaves_out(
        &self,
        frame: &FrameId,
    ) -> bool {
        let output = NodeId::from(
            frame
                .to_string()
                .as_str(),
        );
        let stopped = &self.stopped;
        stopped.contains_key(&frame.node) || stopped.contains_key(&output)
    }
}

/// Returns why no file is written at `revision`, for the foot of the window: what stopped the
/// newest Run, or the node or the fault of the file as a whole that holds every Run back.
fn wrong(
    told: &Told,
    revision: u64,
) -> Option<String> {
    let unwritten = told
        .of(revision)
        .and_then(|collected| {
            collected
                .written
                .as_ref()
                .err()
        });
    let refused = told
        .check
        .as_ref()
        .and_then(|check| {
            check
                .writers
                .as_ref()
                .err()
        });
    // the card of a node says its fault, so the foot only leads to it
    let holds = |fault: &Fault| match &fault.node {
        Some(node) => format!("Run writes nothing while `{node}` is faulty."),
        None => fault.to_string(),
    };
    unwritten
        .map(|fault| format!("The Run did not finish: {fault}"))
        .or_else(|| refused.map(holds))
}

/// Returns the paths of the nodes that a collect leaves out, by the check that was `told`, each
/// with the path of the stopped node that leaves it out: itself, a group card it is under, or
/// that of a node it reads.
fn stopped(
    document: &Document,
    told: &Told,
) -> HashMap<NodeId, NodeId> {
    let known = told.known.as_ref();
    let is_stopped = |path: &str| {
        let at = node(document, known, &path.into());
        at.is_some_and(|node| node.ui["stopped"] == true)
    };
    let own = |path: &str| {
        let ends = iter::once(path.len()).chain(
            path.match_indices('/')
                .map(|(end, _)| end),
        );
        ends.filter_map(|end| path.get(..end))
            .find(|path| is_stopped(path))
            .map(NodeId::from)
    };
    let mut stopped = HashMap::new();
    let found = told
        .check
        .iter()
        .flat_map(|check| &check.nodes);
    // a check lists each node after those it reads
    for (path, found) in found {
        let above = found
            .inputs
            .iter()
            .flatten()
            .find_map(|frame| {
                stopped
                    .get(&frame.node)
                    .cloned()
            });
        if let Some(stop) = own(path.as_str()).or(above) {
            stopped.insert(path.clone(), stop);
        }
    }
    stopped
}
