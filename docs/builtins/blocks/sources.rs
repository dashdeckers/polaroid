//! The sources: scans over files the tests write into a scratch directory, and `table`.

mod csv;
mod each_file;
mod parquet;
mod table;

use polaroid_core::{FrameId, Pipeline};
use polars::prelude::*;
use serde_json::{Value, json};

use crate::core_tests::blocks::Scratch;
use crate::{Result, checked, node, streamed};

/// Returns the pipeline of one node `scan` of the source `block` with `args`.
fn scan(
    block: &str,
    args: Value,
) -> Result<Pipeline> {
    checked(json!([node(
        "scan",
        block,
        json!([]),
        args
    )]))
}

/// Returns the rows of a node of the source `block` with `args`, streamed as a run does.
fn scanned(
    block: &str,
    args: Value,
) -> Result<DataFrame> {
    let plan = scan(block, args)?
        .plans(&[FrameId::new(
            "scan".into(),
            "frame",
        )])
        .into_iter()
        .next()
        .ok_or("no plan")??;
    streamed(plan)
}

/// Returns the faults of a node of the source `block` with `args`, each after its stage.
fn faults(
    block: &str,
    args: Value,
) -> Result<Vec<String>> {
    Ok(scan(block, args)?
        .faults()
        .map(|fault| format!("{:?} {fault}", fault.stage))
        .collect())
}

/// Returns `path` inside `scratch`, as a node writes it.
fn inside(
    scratch: &Scratch,
    path: &str,
) -> String {
    scratch
        .0
        .join(path)
        .display()
        .to_string()
}

/// Returns the names of the columns of `rows`.
fn names(rows: &DataFrame) -> Vec<&str> {
    rows.get_column_names()
        .into_iter()
        .map(PlSmallStr::as_str)
        .collect()
}
