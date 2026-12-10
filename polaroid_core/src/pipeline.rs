//! The pipeline that `check` returns: each node by its path, in order, with its state.

mod plan;
mod walk;

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use indexmap::IndexMap;
use polars::prelude::{LazyFrame, SchemaRef};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::block::Input;
use crate::fault::Fault;
use crate::id::{FrameId, Name, NodeId};
use crate::registry::{Erased, Registry, Writes};

/// A checked document: its nodes by path, their order, and every fault found.
#[derive(Clone, Debug, Default)]
pub struct Pipeline {
    /// The faults of the file as a whole: the one that refuses it, or those that stop nothing.
    pub(crate) file: Vec<Fault>,
    /// Every node by its path, each use followed by the nodes of its group.
    pub(crate) nodes: IndexMap<NodeId, Checked>,
    pub(crate) order: Vec<NodeId>,
    pub(crate) keep: Vec<FrameId>,
    /// The output directory as the file names it; none where it or the file is refused.
    pub(crate) directory: Option<PathBuf>,
    /// The directory a relative source starts at, as `check` was given it.
    pub(crate) pipeline_directory: PathBuf,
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
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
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
        self.file
            .iter()
            .chain(nodes)
    }

    /// Returns the faults of the file as a whole, apart from the fault of each node.
    pub fn file(&self) -> &[Fault] {
        &self.file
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

    /// Returns the frames the file keeps, each led to a frame of the pipeline.
    pub fn kept(&self) -> &[FrameId] {
        &self.keep
    }

    /// Returns the output directory as the file names it, relative to the file; none if refused.
    pub fn directory(&self) -> Option<&Path> {
        self.directory
            .as_deref()
    }

    /// Returns the directory a relative source starts at, as `check` was given it.
    pub fn pipeline_directory(&self) -> &Path {
        &self.pipeline_directory
    }

    /// Returns the block of the node `id`, with the files it reads and writes, if it is not faulty.
    pub fn block(
        &self,
        id: &NodeId,
    ) -> Option<&Erased> {
        self.blocks.get(id)
    }

    /// Returns it with `more` set in the args of the node `id`: the block of that node is read
    /// again by `registry`, and nothing else is checked again. None where the node holds no
    /// block, or its block refuses them.
    #[must_use]
    pub fn given(
        &self,
        registry: &Registry,
        id: &NodeId,
        more: Map<String, Value>,
    ) -> Option<Pipeline> {
        let node = self.nodes.get(id)?;
        let mut args = node.args.clone()?;
        args.as_object_mut()?
            .extend(more);
        let block = registry
            .read(&node.block, &args, &self.pipeline_directory)
            .ok()?;
        let mut given = self.clone();
        *given
            .blocks
            .get_mut(id)? = block;
        given
            .nodes
            .get_mut(id)?
            .args = Some(args);
        Some(given)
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
        self.file == other.file
            && self.nodes == other.nodes
            && self.order == other.order
            && self.keep == other.keep
            && self.directory == other.directory
            && self.pipeline_directory == other.pipeline_directory
            && self.holes == other.holes
            && self.columns == other.columns
    }
}
