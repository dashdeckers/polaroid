//! One card's facts: all that its view needs of its node, and the edits that are made of it.

use iced::{Point, Rectangle, Size};
use polaroid_core::{Document, Fault, FrameId, Node, NodeId, State};
use polaroid_edit::{Edit, Place, Root, Spot};
use polaroid_work::{Check, Known};
use serde_json::{Value, json};

use super::ports::ports;
use crate::theme::{card, tile};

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
    pub is_open: bool,
    pub status: Status,
    /// Why it is faulty, or what it waits for.
    pub wrong: Option<String>,
    pub inputs: usize,
    pub outputs: Vec<String>,
    /// The frame it shows, which its tick keeps; none where its node gives no frame.
    pub shows: Option<FrameId>,
    pub is_kept: bool,
    pub is_stopped: bool,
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
        let (status, wrong) = stands(node, check);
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
        let shows = outputs
            .first()
            .map(|output| FrameId {
                node: node.id.clone(),
                output: output.clone(),
            });
        Card {
            spot,
            id: node.id.clone(),
            block: node.block.clone(),
            bounds: Rectangle::new(place, size),
            is_open,
            status,
            wrong,
            inputs,
            outputs,
            is_kept: shows
                .as_ref()
                .is_some_and(|frame| {
                    document
                        .keep
                        .contains(frame)
                }),
            shows,
            is_stopped: is_set("stopped"),
        }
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
