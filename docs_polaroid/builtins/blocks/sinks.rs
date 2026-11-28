//! The blocks that write a file: CSV and Parquet, checked and run into an output directory.

mod columns;
mod csv;
mod parquet;

use std::fs;

use polaroid_core::FrameId;
use polaroid_run::{Mode, Output, run};
use polars::prelude::*;
use serde_json::{Value, json};

use crate::core_tests::blocks::Scratch;
use crate::{Result, checked, node};

/// Returns the rows `n` 1 and 2, a node `more` of `block` over them, and a node `write` of `sink`.
pub(super) fn writing(
    block: &str,
    exprs: Expr,
    sink: &str,
    args: Value,
) -> Result<Value> {
    let exprs = serde_json::to_value([exprs])?;
    Ok(json!([
        node(
            "rows",
            "rows",
            json!([]),
            json!({ "columns": { "n": [1, 2] } })
        ),
        node(
            "more",
            block,
            json!(["rows/frame"]),
            json!({ "exprs": exprs })
        ),
        node("write", sink, json!(["more/frame"]), args),
    ]))
}

/// Returns the rows `n` 1 and 2 with a text `s` beside them, and a node `write` of `sink`.
pub(super) fn texts(
    sink: &str,
    args: Value,
) -> Result<Value> {
    writing("with_columns", lit("a;b").alias("s"), sink, args)
}

/// Runs `nodes` into a new output directory, and returns the bytes of `path` and `write`'s frame.
pub(super) fn written(
    nodes: Value,
    path: &str,
) -> Result<(Vec<u8>, DataFrame)> {
    let scratch = Scratch::new();
    let pipeline = scratch
        .0
        .join("plant.json");
    fs::write(&pipeline, "{}")?;
    let output = Output::open(
        &scratch
            .0
            .join("out"),
        &pipeline,
    )?;
    let frame = FrameId::try_from("write/frame".to_owned())?;
    let mut frames = run(
        &checked(nodes)?,
        &[frame],
        &["write".into()],
        &output,
        Mode::Swap,
    )?;
    let bytes = fs::read(
        output
            .directory()
            .join(path),
    )?;
    Ok((
        bytes,
        frames
            .pop()
            .ok_or("no frame")?,
    ))
}
