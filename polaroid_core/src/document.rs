//! The pipeline file, field for field, and which fields are left out when empty.

mod file;
mod unique;

use std::path::{Path, PathBuf};

use indexmap::IndexMap;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

pub use self::file::{Unread, read};
use crate::id::{FrameId, Name, NodeId};

/// The pipeline file, field for field; nothing in it is checked yet.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Document {
    /// The version of Polars the file is for.
    pub polars: String,
    /// The directory the pipeline writes in, a relative path inside the file's own directory.
    #[serde(default = "out", skip_serializing_if = "is_out")]
    pub directory: PathBuf,
    pub nodes: Vec<Node>,
    /// The frames a run keeps, each collected whole first; only its readers share a random draw.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub keep: Vec<FrameId>,
    /// Expressions by name, each in Polars' JSON.
    #[serde(default, skip_serializing_if = "IndexMap::is_empty")]
    pub expressions: IndexMap<Name, Value>,
    /// Plain JSON by name.
    #[serde(default, skip_serializing_if = "IndexMap::is_empty")]
    pub values: IndexMap<Name, Value>,
    #[serde(default, skip_serializing_if = "IndexMap::is_empty")]
    pub groups: IndexMap<Name, Group>,
    /// Anything the caller keeps; the core carries it and never reads it.
    #[serde(default, skip_serializing_if = "Value::is_null")]
    pub ui: Value,
}

/// One node of a file or of a group.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Node {
    pub id: NodeId,
    /// The name of a registered block, or of a group.
    pub block: String,
    /// The frame each input reads, or `None` where it is not wired.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub inputs: Vec<Option<FrameId>>,
    #[serde(default = "no_args")]
    pub args: Value,
    /// The value each hole is given, by the hole's name.
    #[serde(default, skip_serializing_if = "Map::is_empty")]
    pub with: Map<String, Value>,
    /// True, false, or a name that resolves to one; a node not enabled hands its first input on.
    #[serde(default = "on", skip_serializing_if = "is_on")]
    pub enabled: Value,
    /// Anything the caller keeps; the core carries it and never reads it.
    #[serde(default, skip_serializing_if = "Value::is_null")]
    pub ui: Value,
}

/// Nodes under a name, used as one node.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Group {
    /// The value each hole has when a use leaves it out, by the hole's name; plain JSON.
    #[serde(default, skip_serializing_if = "Map::is_empty")]
    pub defaults: Map<String, Value>,
    pub nodes: Vec<Node>,
}

/// Returns empty args, for a node the file gives none.
fn no_args() -> Value {
    Value::Object(Map::new())
}

/// Returns `out`, the output directory of a file that names none.
fn out() -> PathBuf {
    PathBuf::from("out")
}

/// Checks whether `directory` is `out`, which is not written.
fn is_out(directory: &Path) -> bool {
    directory == out()
}

/// Returns `true`, the `enabled` of a node the file gives none.
fn on() -> Value {
    Value::Bool(true)
}

/// Checks whether `enabled` is `true`, which is not written.
fn is_on(enabled: &Value) -> bool {
    matches!(enabled, Value::Bool(true))
}
