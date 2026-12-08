//! A node added by what it is of: under a free id, with nothing of its own, where it is to lie.

use polaroid_core::{Document, FrameId, Name, Node, NodeId};
use serde_json::{Map, Value, json};

use crate::edit::Edit;
use crate::free::free_id;
use crate::place::{List, Spot};

/// Returns a node of `block` that reads `inputs` and has nothing else of its own.
pub(crate) fn plain(
    id: NodeId,
    block: &str,
    inputs: Vec<Option<FrameId>>,
) -> Node {
    Node {
        id,
        block: block.to_owned(),
        inputs,
        args: json!({}),
        with: Map::new(),
        enabled: Value::Bool(true),
        ui: Value::Null,
    }
}

/// Returns the edit that adds a node of `block`, or a card of the group of that name, to
/// `list`: under a free id, unwired, lying at `at`.
pub fn added(
    document: &Document,
    list: &List,
    block: &str,
    at: (i64, i64),
) -> Edit {
    let node = Node {
        ui: json!({ "x": at.0, "y": at.1 }),
        ..plain(free_id(document, list, block), block, Vec::new())
    };
    Edit::Add(list.clone(), vec![node])
}

/// Returns the edit that puts the nodes of the group `name` into `list` at `at`, as a copy
/// that follows no later edit of the group: a card of it is added, and ungrouped.
pub fn copied_in(
    document: &Document,
    list: &List,
    name: &Name,
    at: (i64, i64),
) -> Edit {
    let card = Spot {
        list: list.clone(),
        at: list
            .own(document)
            .map_or(0, <[Node]>::len),
    };
    Edit::All(vec![
        added(document, list, name.as_str(), at),
        Edit::Ungroup(card),
    ])
}
