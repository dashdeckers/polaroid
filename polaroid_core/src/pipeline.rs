//! The pipeline that `check` returns: each node by its path, in order, with its state.

mod plan;
mod walk;

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use indexmap::IndexMap;
use polars::prelude::{LazyFrame, SchemaRef};
use serde_json::Value;

use crate::block::Input;
use crate::fault::Fault;
use crate::id::{FrameId, Name, NodeId};
use crate::registry::{Erased, Writes};

/// A checked document: its nodes by path, their order, and every fault found.
#[derive(Clone, Debug, Default)]
pub struct Pipeline {
    /// The fault that refuses the whole file; a pipeline that has one has no nodes.
    pub(crate) refused: Option<Fault>,
    /// Every node by its path, each use followed by the nodes of its group.
    pub(crate) nodes: IndexMap<NodeId, Checked>,
    pub(crate) order: Vec<NodeId>,
    pub(crate) outputs: Vec<FrameId>,
    /// The output directory as the file names it, or why it is refused; none in a refused file.
    pub(crate) directory: Option<Result<PathBuf, Fault>>,
    /// The holes of each group as the schema of an object, or why they cannot be told.
    pub(crate) holes: IndexMap<Name, Result<Value, Fault>>,
    /// The block of each node that is not faulty, read from its args.
    pub(crate) blocks: HashMap<NodeId, Erased>,
    /// The columns of each output of each sound node, in the order of its block's outputs.
    pub(crate) columns: HashMap<NodeId, IndexMap<String, SchemaRef>>,
}

/// A node after unfolding: its block or group, the frames it reads, its args, and its state.
#[derive(Clone, Debug, PartialEq)]
pub struct Checked {
    /// The name of its block, or of the group it uses.
    pub block: String,
    /// True for a use of a group, which reads nothing.
    pub is_use: bool,
    /// The frame each input reads, or `None` where it is not wired or leads to no node.
    pub inputs: Vec<Option<FrameId>>,
    /// Its args with every name resolved, or what a use gives; none where they do not resolve.
    pub args: Option<Value>,
    /// False when its `enabled` resolved to false: it hands its first input on and writes nothing.
    pub enabled: bool,
    pub state: State,
}

/// A sound node that writes and is enabled: the frame it writes, its target, and how.
pub struct Writing<'a> {
    pub frame: FrameId,
    pub target: &'a Path,
    pub writes: &'a Writes,
}

/// A node's state: ready to plan, waiting for a wire here or above, or faulty.
#[derive(Clone, Debug, PartialEq)]
pub enum State {
    Sound,
    /// An input of it or of a node above it is not wired; it is no fault.
    Incomplete(Fault),
    /// The first of its faults by the order of precedence.
    Faulty(Fault),
}

impl Pipeline {
    /// Returns the faults of the file, then the fault of each node in order.
    pub fn faults(&self) -> impl Iterator<Item = &Fault> {
        let nodes = self
            .order
            .iter()
            .filter_map(|id| {
                match self
                    .nodes
                    .get(id)?
                    .state
                {
                    State::Faulty(ref fault) => Some(fault),
                    _ => None,
                }
            });
        let directory = self
            .directory
            .as_ref()
            .and_then(|directory| {
                directory
                    .as_ref()
                    .err()
            });
        self.refused
            .iter()
            .chain(directory)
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

    /// Returns the output directory as the file names it, relative to the file; none if refused.
    pub fn directory(&self) -> Option<&Path> {
        self.directory
            .as_ref()?
            .as_deref()
            .ok()
    }

    /// Returns the block of the node `id`, with the files it reads and writes, if it is not faulty.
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

/// Returns the plans of a node's outputs: its block's, or its first input alone if not enabled.
pub(crate) fn plan(
    block: &Erased,
    enabled: bool,
    inputs: Vec<Input>,
) -> Result<Vec<LazyFrame>, Fault> {
    if enabled {
        return block.plan(inputs);
    }
    Ok(inputs
        .into_iter()
        .take(1)
        .map(|input| input.frame)
        .collect())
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
            && self.directory == other.directory
            && self.holes == other.holes
            && self.columns == other.columns
    }
}
