//! Kernels by name, each what it takes and the call that makes its expression.

use std::sync::Arc;

use indexmap::IndexMap;
use polars::prelude::Expr;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::fault::Refusal;
use crate::schema::acyclic;

/// A kernel's call: from the input expressions and the kwargs to the expression that calls it.
pub(crate) type Call = dyn Fn(&[Expr], &Value) -> Result<Expr, Refusal> + Send + Sync;

/// A kernel as the table keeps it: what it takes and its call, or why it is refused.
pub(crate) type Made = Result<(Takes, Arc<Call>), String>;

/// What a kernel takes: its inputs and its kwargs.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Takes {
    /// The names of its inputs, in the order they are given.
    pub inputs: Vec<String>,
    /// The JSON schema of its kwargs, with its own `$defs`.
    pub kwargs: Value,
}

/// A kernel or a refusal, by name, for `Kernels::new`.
pub struct Entry {
    name: String,
    made: Made,
}

/// The kernels a caller hands the check, by name, in the order they were given.
#[derive(Clone, Default)]
pub struct Kernels {
    entries: IndexMap<String, Made>,
}

/// Returns the entry of the kernel `name`, which takes the inputs named in `inputs`, in that
/// order, and the kwargs that the JSON schema `kwargs` describes.
pub fn kernel(
    name: impl Into<String>,
    inputs: &[&str],
    kwargs: &Value,
    call: impl Fn(&[Expr], &Value) -> Result<Expr, Refusal> + Send + Sync + 'static,
) -> Entry {
    let takes = Takes {
        inputs: inputs
            .iter()
            .map(ToString::to_string)
            .collect(),
        kwargs: acyclic(kwargs),
    };
    Entry {
        name: name.into(),
        made: Ok((takes, Arc::new(call))),
    }
}

/// Returns an entry that refuses `name`, and each `name.<x>` with no entry of its own, for `why`.
pub fn refused(
    name: impl Into<String>,
    why: impl Into<String>,
) -> Entry {
    Entry {
        name: name.into(),
        made: Err(why.into()),
    }
}

impl Kernels {
    /// Makes the table of `entries` in their order; a name given twice keeps its first entry.
    pub fn new(entries: impl IntoIterator<Item = Entry>) -> Kernels {
        let mut table = Kernels::default();
        for entry in entries {
            table
                .entries
                .entry(entry.name)
                .or_insert(entry.made);
        }
        table
    }

    /// Returns each name with what its kernel takes, or why it is refused.
    pub fn list(&self) -> impl Iterator<Item = (&str, Result<&Takes, &str>)> {
        self.entries
            .iter()
            .map(|(name, made)| {
                let takes = made
                    .as_ref()
                    .map(|(takes, _)| takes)
                    .map_err(String::as_str);
                (name.as_str(), takes)
            })
    }

    /// Returns the kernel `name`, else the refusal of the name before its first `.`, else none.
    pub(crate) fn get(
        &self,
        name: &str,
    ) -> Option<&Made> {
        let family = name
            .split_once('.')
            .and_then(|(family, _)| {
                self.entries
                    .get(family)
            })
            .filter(|made| made.is_err());
        self.entries
            .get(name)
            .or(family)
    }
}
