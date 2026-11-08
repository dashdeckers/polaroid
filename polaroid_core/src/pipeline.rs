//! The pipeline that `check` returns: each node by its path, in order, with its fault.

use indexmap::IndexMap;

use crate::fault::Fault;
use crate::id::{FrameId, NodeId};

/// A checked document: its nodes by path, their order, and every fault found.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Pipeline {
    /// The fault of the whole file; a pipeline that has one has no nodes.
    pub(crate) refused: Option<Fault>,
    /// Every node by its path, each use followed by the nodes of its group.
    pub(crate) nodes: IndexMap<NodeId, Checked>,
    pub(crate) order: Vec<NodeId>,
    pub(crate) outputs: Vec<FrameId>,
}

/// A node after unfolding: its block or group, the frames it reads, and its fault.
#[derive(Clone, Debug, PartialEq)]
pub struct Checked {
    /// The name of its block, or of the group it uses.
    pub block: String,
    /// True for a use of a group, which reads nothing.
    pub is_use: bool,
    /// The frame each input reads, or `None` where it is not wired; a use reads none.
    pub inputs: Vec<Option<FrameId>>,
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
}
