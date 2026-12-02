//! The ports of a new group, and the nodes it is made of with the places they stood at.

use indexmap::IndexSet;
use polaroid_core::{FrameId, Node, NodeId};
use serde_json::{Map, Value, json};

/// A port of a new group: its id, and the frame it stands for.
pub(super) type Port = (NodeId, FrameId);

/// A node, with the place it stood at in its list.
pub(super) type Stood = (usize, Node);

/// Returns a port for each of `frames`, once, under `stem_1`, `stem_2`, … that no node has.
pub(super) fn ports<'a>(
    stem: &str,
    frames: impl Iterator<Item = &'a FrameId>,
    inner: &[Stood],
) -> Vec<Port> {
    let frames: IndexSet<&FrameId> = frames.collect();
    (1..)
        .map(|n| format!("{stem}_{n}"))
        .filter(|id| !has(inner, id))
        .map(|id| NodeId::from(id.as_str()))
        .zip(
            frames
                .into_iter()
                .cloned(),
        )
        .collect()
}

/// Returns the id of the port among `ports` that stands for `frame`.
pub(super) fn port<'a>(
    ports: &'a [Port],
    frame: &FrameId,
) -> Option<&'a NodeId> {
    ports
        .iter()
        .find(|(_, known)| known == frame)
        .map(|(id, _)| id)
}

/// Checks whether one of `nodes` has the id `id`.
pub(super) fn has(
    nodes: &[Stood],
    id: &str,
) -> bool {
    nodes
        .iter()
        .any(|(_, node)| node.id.as_str() == id)
}

/// Returns each frame that the nodes read, in their order.
pub(super) fn wires(nodes: &[Stood]) -> impl Iterator<Item = &FrameId> {
    nodes
        .iter()
        .flat_map(|(_, node)| &node.inputs)
        .flatten()
}

/// Returns a node of `block` that reads `inputs` and has nothing else of its own.
pub(super) fn plain(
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
