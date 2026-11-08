//! The flat nodes that unfolding makes, and that every later step of `check` reads.

use std::collections::HashMap;

use crate::document::{Group, Node};
use crate::fault::Fault;
use crate::id::{FrameId, Name, NodeId};

/// A node of the unfolded list: its path, the node as the file has it, its kind and its wires.
pub(super) struct Flat<'a> {
    pub(super) id: NodeId,
    pub(super) stored: &'a Node,
    pub(super) kind: Kind<'a>,
    /// The place of the use it is under; none at the top of the file.
    pub(super) parent: Option<usize>,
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
    Path(FrameId),
    /// A frame as the file writes it; its node has a `/`, so it names no node.
    Nowhere(FrameId),
}

/// Faults by the place of their node in the unfolded list; `check` adds the node.
pub(super) type Found = HashMap<usize, Fault>;

impl Wire {
    /// Returns the frame of the wire, by path or as the file writes it.
    pub(super) fn frame(&self) -> &FrameId {
        match self {
            Wire::Path(frame) | Wire::Nowhere(frame) => frame,
        }
    }
}
