//! The questions a window asks a worker.

use std::ops::Range;
use std::path::PathBuf;
use std::sync::Arc;

use polaroid_core::{Document, FrameId, NodeId};
use serde::{Deserialize, Serialize};

/// A question the window asks a worker.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Ask {
    /// Opens a pipeline file's surroundings: its plugins, and with them the blocks and kernels.
    Open {
        /// None for a file never saved, which has the plugins of the user and the program alone.
        file: Option<PathBuf>,
        /// Plugins beside the file allowed for this session alone, as `--allow` names them.
        allow: Vec<String>,
    },
    /// Checks the file as it stands at `revision`.
    Check {
        revision: u64,
        document: Arc<Document>,
        /// The nodes whose columns and resolved args the window shows now.
        shown: Vec<NodeId>,
    },
    /// Collects frames of the file as it stands at `revision` and, for the writers named, writes.
    Collect {
        revision: u64,
        document: Arc<Document>,
        frames: Vec<Want>,
        /// The columns whose values or range an open form offers.
        facts: Vec<Fact>,
        writers: Vec<NodeId>,
        /// Whether a person said the output directory may be taken though it holds other files.
        is_handed_over: bool,
    },
    /// The rows of a collected frame from `from`, at most `len` of them.
    Rows {
        frame: FrameId,
        from: usize,
        len: usize,
    },
    /// The cells of a collected frame as text, for the clipboard.
    Copy {
        frame: FrameId,
        rows: Range<usize>,
        columns: Vec<String>,
    },
    /// The picture in a column of one row of a frame, as a plot's, of the part of its data a
    /// person zoomed to, as wide and as tall as a window has room for it.
    Picture {
        frame: FrameId,
        column: String,
        row: usize,
        view: Option<Extent>,
        size: Option<[u32; 2]>,
    },
    /// Looks for the node that made the newest collect fail.
    Locate,
}

/// A frame to collect, and the columns to leave out of it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Want {
    pub frame: FrameId,
    pub without: Vec<String>,
}

/// A column of a frame whose values a form offers.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Fact {
    pub frame: FrameId,
    pub column: String,
    /// True where its least and its most are asked, false where its distinct values are.
    pub is_range: bool,
}

/// The part of a figure to draw: of its horizontal and of its vertical axes, where 0 is the
/// start of an axis of the whole figure and 1 its end; an axis left out is drawn whole.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Extent {
    pub x: Option<(f64, f64)>,
    pub y: Option<(f64, f64)>,
}
