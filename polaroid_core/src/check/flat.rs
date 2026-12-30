//! The flat nodes that unfolding makes, and that every later step of `check` reads.

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::LazyLock;

use indexmap::IndexMap;
use serde_json::Value;

use super::file::{calls_library, written};
use crate::document::{Document, Group, Node};
use crate::fault::Fault;
use crate::id::{FrameId, Name, NodeId};
use crate::registry::{Registry, plugin_and_group};

/// Names no expression, value or group: what a node in a group of a plugin sees of the file.
static NO_NAMES: LazyLock<Document> = LazyLock::new(|| Document {
    polars: String::new(),
    directory: PathBuf::new(),
    nodes: Vec::new(),
    keep: Vec::new(),
    expressions: IndexMap::new(),
    values: IndexMap::new(),
    groups: IndexMap::new(),
    ui: Value::Null,
});

/// A node of the unfolded list: its path, the node as the file has it, its kind and its wires.
pub(super) struct Flat<'a> {
    pub(super) id: NodeId,
    pub(super) stored: &'a Node,
    pub(super) kind: Kind<'a>,
    /// The place of the use it is under; none at the top of the file.
    pub(super) parent: Option<usize>,
    /// The document whose names its list sees: an empty one inside a group of a plugin.
    pub(super) sees: &'a Document,
    /// The wire of each input, or `None` where it is not wired; a use has none.
    pub(super) inputs: Vec<Option<Wire>>,
}

/// A node of a block, or a use of a group.
#[derive(Clone, Copy)]
pub(super) enum Kind<'a> {
    Block,
    Use(&'a Name, &'a Group),
}

/// A wire after unfolding.
#[derive(Clone)]
pub(super) enum Wire {
    /// A frame by its path in the pipeline.
    Path(Read),
    /// A frame as the file writes it; its node has a `/`, so it names no node.
    Nowhere(FrameId),
}

/// A frame that is read: where it leads in the pipeline, and how its reader names it.
#[derive(Clone)]
pub(super) struct Read {
    pub(super) frame: FrameId,
    /// The wire as the file writes it, under the path of the use it is in.
    pub(super) written: FrameId,
}

/// Faults by the place of their node in the unfolded list; `check` adds the node.
pub(super) type Found = HashMap<usize, Fault>;

/// Returns `document`, or an empty one inside a group of a plugin.
pub(super) fn sees(
    document: &Document,
    in_plugin: bool,
) -> &Document {
    match in_plugin {
        true => &NO_NAMES,
        false => document,
    }
}

/// Returns the group called `block`: a group of a plugin if it has a `.`, else one of `document`.
pub(super) fn group<'a>(
    block: &str,
    document: &'a Document,
    registry: &'a Registry,
) -> Option<(&'a Name, &'a Group)> {
    match plugin_and_group(block) {
        Some(_) => registry.group(block),
        None => document
            .groups
            .get_key_value(block),
    }
}

/// Returns why a group of a plugin is refused whole: by an id, or for calling a library by path.
pub(super) fn whole(
    name: &Name,
    group: &Group,
) -> Option<String> {
    plugin_and_group(name.as_str())?;
    let calls = written(&group.nodes)
        .chain(
            group
                .defaults
                .values(),
        )
        .any(calls_library);
    NodeId::refused(
        group
            .nodes
            .iter()
            .map(|node| &node.id),
    )
    .or_else(|| {
        calls.then(|| {
            "the group calls a library by its path with `FfiPlugin`, and a group may load none"
                .to_owned()
        })
    })
}

impl Wire {
    /// Returns the frame of the wire, by path or as the file writes it.
    pub(super) fn frame(&self) -> &FrameId {
        match self {
            Wire::Path(read) => &read.frame,
            Wire::Nowhere(frame) => frame,
        }
    }
}
