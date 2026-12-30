//! Faults as data: the stage that found them, the node, arg and row, and why.

mod caught;

use std::fmt;

use polars::prelude::PolarsError;
use serde::{Deserialize, Serialize};

pub use self::caught::caught;
use crate::id::NodeId;

/// A fault: the stage that found it, the node, arg and row it is about, and why.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Fault {
    pub node: Option<NodeId>,
    pub at: Option<Pointer>,
    pub row: Option<usize>,
    pub stage: Stage,
    pub why: String,
}

/// The step that found a fault, which tells the caller what it can do about it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Stage {
    File,
    Graph,
    Args,
    Plan,
    Columns,
    Output,
    Run,
    Panic,
}

/// A block's refusal: the block knows its args but not its node.
#[derive(Clone, Debug, PartialEq)]
pub struct Refusal {
    pub at: Option<Pointer>,
    pub row: Option<usize>,
    pub why: String,
}

/// A JSON pointer as RFC 6901 writes it: `/predicates/0`, with `~1` for `/` and `~0` for `~`.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Pointer(String);

impl Fault {
    /// Makes a fault of `stage` about no node, arg or row.
    pub fn new(
        stage: Stage,
        why: impl Into<String>,
    ) -> Fault {
        Fault {
            node: None,
            at: None,
            row: None,
            stage,
            why: why.into(),
        }
    }

    /// Turns a refusal into a fault of `stage`; the caller adds the node.
    pub fn refused(
        stage: Stage,
        refusal: Refusal,
    ) -> Fault {
        Fault {
            node: None,
            at: refusal.at,
            row: refusal.row,
            stage,
            why: refusal.why,
        }
    }
}

impl Refusal {
    /// Makes a refusal about the arg at the pointer `at`.
    pub fn at(
        at: &str,
        why: impl Into<String>,
    ) -> Refusal {
        Refusal {
            at: Some(at.into()),
            row: None,
            why: why.into(),
        }
    }

    /// Makes a refusal about no single arg.
    pub fn of(why: impl Into<String>) -> Refusal {
        Refusal {
            at: None,
            row: None,
            why: why.into(),
        }
    }
}

impl Pointer {
    /// Returns the pointer as text.
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// Returns each key of the pointer, unescaped.
    pub fn keys(&self) -> impl Iterator<Item = String> {
        self.0
            .split('/')
            .skip(1)
            .map(|key| {
                key.replace("~1", "/")
                    .replace("~0", "~")
            })
    }

    /// Returns the pointer with `key` added, escaped.
    pub fn join(
        &self,
        key: &str,
    ) -> Pointer {
        let key = key
            .replace('~', "~0")
            .replace('/', "~1");
        Pointer(format!("{}/{key}", self.0))
    }
}

impl From<&str> for Pointer {
    fn from(at: &str) -> Pointer {
        Pointer(at.to_owned())
    }
}

impl From<PolarsError> for Refusal {
    /// Makes a refusal about no single arg, with the first paragraph of Polars' message as reason.
    fn from(error: PolarsError) -> Refusal {
        Refusal::of(first_paragraph(&error.to_string()))
    }
}

impl fmt::Display for Fault {
    /// Writes `node, at /predicates/0, row 3: why`, or just the reason if it is about nothing.
    fn fmt(
        &self,
        f: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        let about: Vec<String> = [
            self.node
                .as_ref()
                .map(NodeId::to_string),
            self.at
                .as_ref()
                .map(|at| format!("at {}", at.as_str())),
            self.row
                .map(|row| format!("row {row}")),
        ]
        .into_iter()
        .flatten()
        .collect();
        match about.is_empty() {
            true => f.write_str(&self.why),
            false => write!(f, "{}: {}", about.join(", "), self.why),
        }
    }
}

impl std::error::Error for Fault {}

/// Returns the first paragraph of `text`, a message of Polars. After a blank line Polars writes its
/// own plan, and advice about arguments of Python.
pub fn first_paragraph(text: &str) -> &str {
    text.split_once("\n\n")
        .map_or(text, |(first, _)| first)
}
