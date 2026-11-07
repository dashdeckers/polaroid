//! What went wrong, as data: who found it, about which node, arg and row, and why.

mod caught;

use std::fmt;

use polars::prelude::PolarsError;
use serde::{Deserialize, Serialize};

pub use self::caught::caught;
use crate::id::NodeId;

/// What went wrong, who found it, and where: a node, an arg of it, a row of its frame.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Fault {
    pub node: Option<NodeId>,
    pub at: Option<Pointer>,
    pub row: Option<usize>,
    pub stage: Stage,
    pub why: String,
}

/// Who made a fault, and so what the caller can do about it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Stage {
    File,
    Graph,
    Args,
    Plan,
    Columns,
    Run,
    Panic,
}

/// What a block returns when it refuses: it knows its args, and not its node.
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
    /// A fault of `stage` about no node, no arg and no row.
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

    /// The fault of a refusal at `stage`; the caller, who knows the node, names it.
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
    /// A refusal about the arg at the JSON pointer `at`.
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

    /// A refusal about no one arg.
    pub fn of(why: impl Into<String>) -> Refusal {
        Refusal {
            at: None,
            row: None,
            why: why.into(),
        }
    }
}

impl Pointer {
    /// The pointer as it is written.
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// Each key it steps through, unescaped.
    pub fn keys(&self) -> impl Iterator<Item = String> {
        self.0
            .split('/')
            .skip(1)
            .map(|key| {
                key.replace("~1", "/")
                    .replace("~0", "~")
            })
    }

    /// The pointer one key further, escaped.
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
    /// A refusal about no one arg, with Polars' message as its reason.
    fn from(error: PolarsError) -> Refusal {
        Refusal::of(error.to_string())
    }
}

impl fmt::Display for Fault {
    /// `node, at /predicates/0, row 3: why`, or the reason alone where it is about nothing.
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
