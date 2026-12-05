//! One card's facts: all that its view needs of its node, and the edits that are made of it.

use iced::{Point, Rectangle, Size};
use polaroid_core::{Document, Fault, FrameId, Node, NodeId, State};
use polaroid_edit::{Edit, Place, Root, Spot};
use polaroid_work::{Check, Found, Known};
use serde_json::{Value, json};

use super::Form;
use super::ports::ports;
use crate::theme::{card, tile};

/// How a node stands: not known or waiting for a wire, checked, or faulty.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    Unknown,
    Checked,
    Faulty,
}

/// An input of a card: its name, and the frame it reads where it is wired.
#[derive(Clone, Debug, PartialEq)]
pub struct Input {
    pub name: String,
    pub reads: Option<FrameId>,
}

/// An output of a card: the frame it gives, and whether the file keeps it.
#[derive(Clone, Debug, PartialEq)]
pub struct Output {
    pub frame: FrameId,
    pub is_kept: bool,
}

/// One card's facts: all its view needs, so the view reads no file and asks no question.
#[derive(Clone, Debug, PartialEq)]
pub struct Card {
    pub spot: Spot,
    pub id: NodeId,
    pub block: String,
    /// What its block says of itself, which the open card shows.
    pub help: Option<String>,
    pub bounds: Rectangle,
    pub is_open: bool,
    /// False where its node is switched off, and hands its first input on.
    pub is_enabled: bool,
    pub status: Status,
    /// Why it is faulty, or what it waits for.
    pub wrong: Option<String>,
    pub inputs: Vec<Input>,
    pub outputs: Vec<Output>,
    /// Which of its outputs it shows, as its `ui` names it: the first where it names none.
    pub shows: usize,
    pub is_stopped: bool,
    /// Its form where it is open; a tile has none.
    pub form: Form,
}

impl Card {
    /// Returns the facts of `node`, which stands at `spot` of `document` and lies at `place`.
    pub(super) fn new(
        spot: Spot,
        node: &Node,
        place: Point,
        document: &Document,
        known: Option<&Known>,
        check: Option<&Check>,
    ) -> Card {
        let (inputs, outputs) = ports(node, document, known);
        let found = check.and_then(|check| {
            check
                .nodes
                .get(&node.id)
        });
        let (status, wrong) = stands(found);
        let ui = |key: &str| node.ui.get(key);
        let is_set = |key: &str| ui(key).and_then(Value::as_bool) == Some(true);
        let side = |key: &str, open: f32, least: f32| {
            let side = ui(key).and_then(Value::as_f64);
            side.map_or(open, |side| least.max(side as f32))
        };
        let is_open = is_set("open");
        let size = match is_open {
            true => Size::new(
                side("w", card::OPEN.width, card::LEAST.width),
                side("h", card::OPEN.height, card::LEAST.height),
            ),
            false => tile::SIZE,
        };
        let shows = ui("frame")
            .and_then(Value::as_str)
            .and_then(|shown| {
                outputs
                    .iter()
                    .position(|output| output == shown)
            });
        let form = match is_open {
            true => Form::new(node, known, check),
            false => Form::default(),
        };
        let input = |(nth, name)| Input {
            name,
            reads: node
                .inputs
                .get(nth)
                .cloned()
                .flatten(),
        };
        let output = |output| {
            let frame = FrameId {
                node: node.id.clone(),
                output,
            };
            Output {
                is_kept: document
                    .keep
                    .contains(&frame),
                frame,
            }
        };
        Card {
            spot,
            id: node.id.clone(),
            block: node.block.clone(),
            help: known.and_then(|known| help(known, &node.block)),
            bounds: Rectangle::new(place, size),
            is_open,
            // off by a plain `false`, or by a name that a check resolved to it
            is_enabled: node.enabled != json!(false) && found.is_none_or(|found| found.is_enabled),
            status,
            wrong,
            inputs: inputs
                .into_iter()
                .enumerate()
                .map(input)
                .collect(),
            outputs: outputs
                .into_iter()
                .map(output)
                .collect(),
            shows: shows.unwrap_or_default(),
            is_stopped: is_set("stopped"),
            form,
        }
    }

    /// Returns the output it shows, or none where its node gives no frame.
    pub fn shown(&self) -> Option<&Output> {
        self.outputs
            .get(self.shows)
    }

    /// Returns the edit that puts `value` at `at` of its node, or takes out what is there.
    pub fn put(
        &self,
        at: &str,
        value: Option<Value>,
    ) -> Edit {
        let place = Place {
            root: Root::Node(self.spot.clone()),
            at: at.into(),
        };
        Edit::Put(place, value)
    }

    /// Returns the edit that sets what its node's `ui` says at `at`, where to say nothing is no.
    pub fn set(
        &self,
        at: &str,
        is_set: bool,
    ) -> Edit {
        self.put(at, is_set.then(|| json!(true)))
    }
}

/// Returns what `block` says of itself: the description of its schema, or of what that refers to.
fn help(
    known: &Known,
    block: &str,
) -> Option<String> {
    let schema = &known
        .blocks
        .get(block)?
        .schema;
    let referred = schema["$ref"]
        .as_str()
        .and_then(|at| at.strip_prefix("#/$defs/"))
        .map_or(schema, |name| &known.defs[name]);
    referred["description"]
        .as_str()
        .map(str::to_owned)
}

/// Returns how a node stands as a check `found` it, and why it is faulty or what it waits for.
fn stands(found: Option<&Found>) -> (Status, Option<String>) {
    let why = |fault: &Fault| Some(fault.why.clone());
    match found.map(|found| &found.state) {
        Some(State::Sound) => (Status::Checked, None),
        Some(State::Faulty(fault)) => (Status::Faulty, why(fault)),
        // a node that waits for a wire is not wrong
        Some(State::Incomplete(fault)) => (Status::Unknown, why(fault)),
        None => (Status::Unknown, None),
    }
}
