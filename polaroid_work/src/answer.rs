//! The answers of a worker, as plain data; rows travel beside them as Arrow.

use polaroid_core::{Fault, FrameId, NodeId};
use polars::prelude::{DataFrame, Schema};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::ask::{Extent, Fact};
use crate::check::Check;
use crate::known::Known;

/// An answer of a worker; rows travel beside it as Arrow, not inside the JSON.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Answer {
    Known(Known),
    Checked(Check),
    /// What a collect gave, frame by frame, and whether the writers wrote.
    Collected {
        revision: u64,
        frames: Vec<(FrameId, Result<Head, Fault>)>,
        /// The writers that were asked, which `written` is of.
        writers: Vec<NodeId>,
        facts: Vec<Column>,
        written: Result<(), Fault>,
        /// The bytes held in kept frames now.
        size: u64,
    },
    Rows(Rows),
    Copied(String),
    Picture(Picture),
    Located(Option<Fault>),
    /// A question that has no answer, and why: rows or cells of a frame the newest revision gave
    /// none of, or a plugin that cannot be allowed.
    Refused(String),
}

/// A collected frame: how many rows, and what columns.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Head {
    pub height: usize,
    pub columns: Schema,
}

impl Head {
    /// Returns the head of `rows`.
    pub(crate) fn of(rows: &DataFrame) -> Head {
        Head {
            height: rows.height(),
            columns: Schema::clone(rows.schema()),
        }
    }
}

/// Some rows of a frame, and the collect they are of.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Rows {
    pub revision: u64,
    pub frame: FrameId,
    pub from: usize,
    /// The rows, which travel beside the answer as Arrow.
    #[serde(skip)]
    pub rows: DataFrame,
}

/// One picture of a plot, and what to say under the cursor on it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Picture {
    pub revision: u64,
    pub frame: FrameId,
    pub row: usize,
    /// The view that was asked for.
    pub view: Option<Extent>,
    /// The width and the height that were asked for.
    pub size: Option<[u32; 2]>,
    /// PNG or SVG; or why this row cannot be drawn.
    pub bytes: Result<Vec<u8>, String>,
    pub hover: Option<Hover>,
}

/// What to say under the cursor on a picture: the left, top, right and bottom of each panel's
/// plot area, and each drawn point's place and its words. A place runs from 0 to 1 along the
/// width and along the height of the picture.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Hover {
    pub areas: Vec<[f32; 4]>,
    pub points: Vec<(f32, f32, String)>,
}

/// What a column holds, for a form that offers it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Column {
    pub fact: Fact,
    pub holds: Holds,
}

/// A column's distinct values, or its least and its most.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Holds {
    Values(Vec<Value>),
    Range { least: Value, most: Value },
}
