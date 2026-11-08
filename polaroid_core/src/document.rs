//! The pipeline file, field for field: what it holds and which fields are left out.

mod file;
mod unique;

use indexmap::IndexMap;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::id::{FrameId, Name, NodeId};

/// The pipeline file, field for field. It promises nothing until it is checked.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Document {
    /// The version of Polars the file is for.
    pub polars: String,
    pub nodes: Vec<Node>,
    /// The frames a whole Run returns.
    pub outputs: Vec<FrameId>,
    /// Expressions by name, each as Polars writes an expression in JSON.
    #[serde(default, skip_serializing_if = "IndexMap::is_empty")]
    pub expressions: IndexMap<Name, Value>,
    /// Plain JSON by name.
    #[serde(default, skip_serializing_if = "IndexMap::is_empty")]
    pub values: IndexMap<Name, Value>,
    #[serde(default, skip_serializing_if = "IndexMap::is_empty")]
    pub groups: IndexMap<Name, Group>,
    /// The caller's: the core carries it and never reads it.
    #[serde(default, skip_serializing_if = "Value::is_null")]
    pub ui: Value,
}

/// One node of a file or of a group.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Node {
    pub id: NodeId,
    /// The name of a block of the registry, or of a group.
    pub block: String,
    /// The frame each input reads, or `None` where it is not wired.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub inputs: Vec<Option<FrameId>>,
    #[serde(default = "no_args")]
    pub args: Value,
    /// What each of its holes is given, by the name of the hole.
    #[serde(default, skip_serializing_if = "Map::is_empty")]
    pub with: Map<String, Value>,
    /// The caller's: the core carries it and never reads it.
    #[serde(default, skip_serializing_if = "Value::is_null")]
    pub ui: Value,
}

/// Nodes kept under a name and used as one node.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Group {
    pub nodes: Vec<Node>,
}

/// The args of a node that the file gives none.
fn no_args() -> Value {
    Value::Object(Map::new())
}
