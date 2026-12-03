//! A check as data: the core's pipeline without its plans, small however large the file is.

use std::collections::HashMap;

use indexmap::IndexMap;
use polaroid_core::{Fault, FrameId, Name, NodeId, State};
use polars::prelude::Schema;
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// What a check found, as data: the window's whole knowledge of the pipeline.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Check {
    pub revision: u64,
    /// The faults of the file as a whole.
    pub file: Vec<Fault>,
    /// Every node by its path, in the order of the pipeline.
    pub nodes: IndexMap<NodeId, Found>,
    /// The nodes that write, which a whole Run asks for.
    pub writers: Vec<NodeId>,
    /// The holes of each group as a schema, or why they cannot be told.
    pub holes: IndexMap<Name, Result<Value, Fault>>,
    /// The holes of each named expression, in the order a call gives them.
    pub functions: IndexMap<Name, Result<Value, Fault>>,
    /// What the form and the ports of each node asked for need.
    pub shown: HashMap<NodeId, Detail>,
}

/// A node as the check found it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Found {
    /// The name of its block, or of the group it is a card of.
    pub block: String,
    /// The frame each input reads, or none where it is not wired or leads to no node.
    pub inputs: Vec<Option<FrameId>>,
    pub outputs: Vec<String>,
    /// False where its `enabled` resolved to false: it hands its first input on.
    pub is_enabled: bool,
    pub state: State,
}

/// The columns of each input and output of a node, and its args with every name resolved.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Detail {
    pub columns: IndexMap<String, Result<Schema, Fault>>,
    pub args: Option<Value>,
}
