//! Asking a pipeline: the helpers and the example that its tests share.

mod held;
mod levels;
mod once;
mod plan;
mod walk;

use std::collections::HashMap;
use std::error::Error;

use polaroid_core::{FrameId, Pipeline};
use polars::prelude::{DataFrame, LazyFrame, PolarsResult};
use serde_json::{Value, json};

use crate::check::{checked, node, set};

/// The result of a test that may fail in Polars, in `check` or in reading a file.
pub(crate) type Result = std::result::Result<(), Box<dyn Error>>;

/// Returns the frame written `text`, split at its last `/`.
pub(crate) fn frame(text: &str) -> FrameId {
    let (node, output) = text
        .rsplit_once('/')
        .unwrap_or((text, ""));
    FrameId::new(node.into(), output)
}

/// Returns the rows `n` of each of `frames`, planned in one call and collected, or why not.
pub(crate) fn collected(
    pipeline: &Pipeline,
    frames: &[&str],
) -> Vec<std::result::Result<Vec<i64>, String>> {
    collected_with(pipeline, frames, &HashMap::new())
}

/// Returns the rows `n` of each of `frames` as `collected` does, with the frames of `held` read.
pub(crate) fn collected_with(
    pipeline: &Pipeline,
    frames: &[&str],
    held: &HashMap<FrameId, DataFrame>,
) -> Vec<std::result::Result<Vec<i64>, String>> {
    let frames: Vec<FrameId> = frames
        .iter()
        .map(|text| frame(text))
        .collect();
    pipeline
        .plans_with(&frames, held)
        .into_iter()
        .map(|plan| {
            let plan = plan.map_err(|fault| fault.to_string())?;
            numbers(plan).map_err(|e| e.to_string())
        })
        .collect()
}

/// Returns the rows `n` of `plan`, collected.
fn numbers(plan: LazyFrame) -> PolarsResult<Vec<i64>> {
    let rows = plan.collect()?;
    Ok(rows
        .column("n")?
        .i64()?
        .iter()
        .flatten()
        .collect())
}

/// Returns a node `id` that makes the rows 1 to 3 in `n`.
pub(crate) fn rows(id: &str) -> Value {
    let rows = node(id, "rows", json!([]));
    set(rows, "args", json!({ "columns": { "n": [1, 2, 3] } }))
}

/// Returns rows split at `n > 1`, kept rows through a group, a half-wired join, an unknown block.
fn example() -> serde_json::Result<Pipeline> {
    let above = json!({ "BinaryExpr": {
        "left": { "Column": "n" }, "op": "Gt", "right": { "Literal": { "Dyn": { "Int": 1 } } },
    } });
    let split = node("split", "split", json!(["rows/frame"]));
    checked(json!({
        "nodes": [
            rows("rows"),
            set(split, "args", json!({ "predicate": above })),
            node("left", "export", json!(["split/kept"])),
            node("top", "filter", json!(["left/written"])),
            node("half", "join", json!(["rows/frame", null])),
            node("gone", "nothing", json!([])),
        ],
        "collect": ["left/written", "left/kept"],
        "groups": { "export": { "nodes": [
            node("rows", "input", json!([])),
            node("keep", "filter", json!(["rows/frame"])),
            node("written", "output", json!(["keep/frame"])),
        ] } },
    }))
}
