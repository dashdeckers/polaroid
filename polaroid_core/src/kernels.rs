//! Kernels by name, each the schema of its kwargs and the call that makes its expression.

use std::sync::Arc;

use indexmap::IndexMap;
use polars::prelude::Expr;
use serde_json::Value;

use crate::fault::Refusal;
use crate::schema::acyclic;

/// A kernel's call: from the input expressions and the kwargs to the expression that calls it.
pub(crate) type Call = dyn Fn(&[Expr], &Value) -> Result<Expr, Refusal> + Send + Sync;

/// A kernel as the table keeps it: the schema of its kwargs and its call, or why it is refused.
pub(crate) type Made = Result<(Value, Arc<Call>), String>;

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

/// Returns the entry of the kernel `name`, whose kwargs the JSON schema `kwargs` describes.
pub fn kernel(
    name: impl Into<String>,
    kwargs: &Value,
    call: impl Fn(&[Expr], &Value) -> Result<Expr, Refusal> + Send + Sync + 'static,
) -> Entry {
    Entry {
        name: name.into(),
        made: Ok((acyclic(kwargs), Arc::new(call))),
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

    /// Returns each name with the schema of its kwargs and their `$defs`, or why it is refused.
    pub fn list(&self) -> impl Iterator<Item = (&str, Result<&Value, &str>)> {
        self.entries
            .iter()
            .map(|(name, made)| {
                let schema = made
                    .as_ref()
                    .map(|(schema, _)| schema)
                    .map_err(String::as_str);
                (name.as_str(), schema)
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
