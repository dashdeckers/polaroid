//! The pipeline that `check` returns: each node by its path, in order, with its fault.

use std::collections::HashMap;

use indexmap::IndexMap;
use serde_json::Value;

use crate::fault::Fault;
use crate::id::{FrameId, Name, NodeId};
use crate::registry::Erased;

/// A checked document: its nodes by path, their order, and every fault found.
#[derive(Clone, Debug, Default)]
pub struct Pipeline {
    /// The fault of the whole file; a pipeline that has one has no nodes.
    pub(crate) refused: Option<Fault>,
    /// Every node by its path, each use followed by the nodes of its group.
    pub(crate) nodes: IndexMap<NodeId, Checked>,
    pub(crate) order: Vec<NodeId>,
    pub(crate) outputs: Vec<FrameId>,
    /// The holes of each group as the schema of an object, or why they cannot be told.
    pub(crate) holes: IndexMap<Name, Result<Value, Fault>>,
    /// The block of each node that has no fault, read from its args.
    pub(crate) blocks: HashMap<NodeId, Erased>,
}

/// A node after unfolding: its block or group, the frames it reads, its args, and its fault.
#[derive(Clone, Debug, PartialEq)]
pub struct Checked {
    /// The name of its block, or of the group it uses.
    pub block: String,
    /// True for a use of a group, which reads nothing.
    pub is_use: bool,
    /// The frame each input reads, or `None` where it is not wired; a use reads none.
    pub inputs: Vec<Option<FrameId>>,
    /// Its args with every name resolved, or what a use gives; none where they do not resolve.
    pub args: Option<Value>,
    /// The first of its faults by the order of precedence.
    pub fault: Option<Fault>,
}

impl Pipeline {
    /// Returns the fault of the file, then the fault of each node in order.
    pub fn faults(&self) -> impl Iterator<Item = &Fault> {
        let nodes = self
            .order
            .iter()
            .filter_map(|id| {
                self.nodes
                    .get(id)?
                    .fault
                    .as_ref()
            });
        self.refused
            .iter()
            .chain(nodes)
    }

    /// Returns the path of every node, each after the nodes it reads.
    pub fn order(&self) -> &[NodeId] {
        &self.order
    }

    /// Returns the node at the path `id`.
    pub fn node(
        &self,
        id: &NodeId,
    ) -> Option<&Checked> {
        self.nodes.get(id)
    }

    /// Returns the outputs of the file, each led to a frame of the pipeline.
    pub fn outputs(&self) -> &[FrameId] {
        &self.outputs
    }

    /// Returns the block of the node `id`, with the files it reads and writes, if it has no fault.
    pub fn block(
        &self,
        id: &NodeId,
    ) -> Option<&Erased> {
        self.blocks.get(id)
    }

    /// Returns the holes of the group `name` as the schema of an object, or why they are refused.
    pub fn holes(
        &self,
        name: &Name,
    ) -> Option<Result<&Value, &Fault>> {
        self.holes
            .get(name)
            .map(Result::as_ref)
    }
}

impl PartialEq for Pipeline {
    /// Compares all but the blocks, which follow from the block and the args of each node.
    fn eq(
        &self,
        other: &Pipeline,
    ) -> bool {
        self.refused == other.refused
            && self.nodes == other.nodes
            && self.order == other.order
            && self.outputs == other.outputs
            && self.holes == other.holes
    }
}
