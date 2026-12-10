//! What a worker can offer once a file's plugins are decided: blocks, groups, kernels, plugins.

use std::path::PathBuf;

use indexmap::IndexMap;
use polaroid_core::{Group, Kernels, Registry};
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
    /// The plugins directories that were looked in, in their order: beside the file, the
    /// user's, the program's.
    pub directories: Vec<PathBuf>,
    /// A line for a person for each thing found that is no plugin, or why no plugin is looked for.
    pub unused: Vec<String>,
}

impl Known {
    /// Returns what `registry` and `kernels` offer, with how each plugin stands.
    pub(crate) fn new(
        registry: &Registry,
        kernels: &Kernels,
        (libraries, directories): (Vec<Library>, Vec<PathBuf>),
        unused: Vec<String>,
    ) -> Known {
        let offer = |name: &str| {
            let (inputs, outputs) = registry.ports(name)?;
            let offer = Offer {
                inputs: texts(inputs),
                outputs: texts(outputs),
                schema: registry
                    .schema(name)?
                    .clone(),
            };
            Some((name.to_owned(), offer))
        };
        Known {
            blocks: registry
                .names()
                .filter_map(offer)
                .collect(),
            defs: registry
                .defs()
                .clone(),
            groups: registry
                .groups()
                .map(|(name, group)| (name.to_string(), group.clone()))
                .collect(),
            kernels: kernels
                .list()
                .map(|(name, options)| {
                    (
                        name.to_owned(),
                        options
                            .cloned()
                            .map_err(str::to_owned),
                    )
                })
                .collect(),
            libraries,
            directories,
            unused,
        }
    }
}

/// Returns `names` as owned texts.
fn texts(names: &[&str]) -> Vec<String> {
    names
        .iter()
        .map(|name| (*name).to_owned())
        .collect()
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
    /// Its directory, in the plugins directory it was found in.
    pub directory: PathBuf,
    pub standing: Standing,
    /// Its library where a person decides on it: none where it loads by itself or has none.
    pub asked: Option<PathBuf>,
}

/// How a plugin stands: loaded, waiting for a person's word, or refused and why.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Standing {
    Loaded,
    Waiting,
    Refused(String),
}
