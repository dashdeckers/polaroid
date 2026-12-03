//! What a worker can offer once a file's plugins are decided: blocks, groups, kernels, plugins.

use indexmap::IndexMap;
use polaroid_core::Group;
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// What a worker can offer once a file's plugins are decided: all a menu and a form need.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Known {
    /// Each block by name: its inputs, its outputs, and the schema of its args.
    pub blocks: IndexMap<String, Offer>,
    /// The definitions every schema refers into, Polars' `Expr` among them.
    pub defs: Value,
    /// The groups plugins bring, by their full names.
    pub groups: IndexMap<String, Group>,
    /// Each kernel with the schema of its options, or why it cannot be called.
    pub kernels: Vec<(String, Result<Value, String>)>,
    /// Every plugin found beside the file or in the user's directory.
    pub libraries: Vec<Library>,
}

/// A block as a menu and a form need it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Offer {
    pub inputs: Vec<String>,
    pub outputs: Vec<String>,
    pub schema: Value,
}

/// A plugin and how it stands.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Library {
    pub name: String,
    pub standing: Standing,
}

/// How a plugin stands: loaded, waiting for a person's word, or refused and why.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Standing {
    Loaded,
    Waiting,
    Refused(String),
}
