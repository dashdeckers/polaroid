//! The helpers that build a file of nodes, check it, and stream the rows of its block.

use std::path::Path;

use polaroid_core::{Document, FrameId, Kernels, NodeId, Pipeline, Pointer, Stage, caught, check};
use polars::prelude::{DataFrame, Engine, LazyFrame, OptFlags};
use serde_json::{Value, json};

use crate::{Result, registry};

/// Returns the pipeline of `nodes`, checked with the built-in blocks, `rows`, `scan` and `tally`.
pub(crate) fn checked(nodes: Value) -> Result<Pipeline> {
    checked_in(nodes, Path::new(""))
}

/// Returns the pipeline of `nodes`, checked with the built-in blocks, `rows`, `scan` and `tally`
/// in `pipeline_directory`.
pub(crate) fn checked_in(
    nodes: Value,
    pipeline_directory: &Path,
) -> Result<Pipeline> {
    let file = json!({ "polars": polars::VERSION, "nodes": nodes });
    let document: Document = serde_json::from_value(file)?;
    Ok(check(
        &document,
        &registry(),
        &Kernels::default(),
        Some(pipeline_directory),
    ))
}

/// Returns a node `id` of `block` that reads `inputs`, with `args`.
pub(crate) fn node(
    id: &str,
    block: &str,
    inputs: Value,
    args: Value,
) -> Value {
    json!({ "id": id, "block": block, "inputs": inputs, "args": args })
}

/// Returns the nodes of `block` with `args` over a `table` of `rows`, named `rows` and `block`.
pub(crate) fn over(
    rows: Value,
    block: &str,
    args: Value,
) -> Value {
    json!([
        node("rows", "table", json!([]), json!({ "rows": rows })),
        node("block", block, json!(["rows/frame"]), args),
    ])
}

/// Returns the stage, the place and the first line of each fault of `nodes`, all of `block`'s.
pub(crate) fn faults_of(nodes: Value) -> Result<Vec<(Stage, Option<Pointer>, String)>> {
    let pipeline = checked(nodes)?;
    let block = Some(NodeId::from("block"));
    pipeline
        .faults()
        .map(|fault| {
            if fault.node != block {
                return Err(format!("a fault of another node: {fault:?}").into());
            }
            let why = fault
                .why
                .lines()
                .next()
                .unwrap_or_default();
            Ok((fault.stage, fault.at.clone(), why.to_owned()))
        })
        .collect()
}

/// Returns the faults of `block` with `args` over a `table` of `rows`.
pub(crate) fn faults(
    rows: Value,
    block: &str,
    args: Value,
) -> Result<Vec<(Stage, Option<Pointer>, String)>> {
    faults_of(over(rows, block, args))
}

/// Returns the names of the columns the check finds for the node `block`, and its rows streamed.
pub(crate) fn run(nodes: Value) -> Result<(Vec<String>, Result<DataFrame>)> {
    let pipeline = checked(nodes)?;
    let frame = FrameId::new("block".into(), "frame");
    let columns = pipeline
        .columns(&frame)?
        .iter_names()
        .map(|name| name.to_string())
        .collect();
    let plan = pipeline
        .plans(&[frame])
        .into_iter()
        .next()
        .ok_or("no plan")??;
    Ok((columns, streamed(plan)))
}

/// Returns the first line of the error of `rows`, if they failed.
pub(crate) fn stopped(rows: Result<DataFrame>) -> Option<String> {
    let why = rows
        .err()?
        .to_string();
    why.lines()
        .next()
        .map(str::to_owned)
}

/// Collects `plan` with the streaming engine, as a run does, and turns a panic into an error.
pub(crate) fn streamed(plan: LazyFrame) -> Result<DataFrame> {
    let plans = vec![plan.logical_plan];
    let all = caught(|| {
        LazyFrame::collect_all_with_engine(plans, Engine::Streaming, OptFlags::default())
    })??;
    Ok(all
        .into_iter()
        .next()
        .ok_or("no rows")?)
}
