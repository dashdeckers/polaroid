//! The blocks that left the built-ins, rebuilt in plain polaroid as the groups of `utils`.

mod between;
mod picks;
mod sample;
mod split;

use std::fs;
use std::path::Path;

use polaroid_builtins::blocks;
use polaroid_core::{Document, Fault, FrameId, Kernels, Pipeline, Registry, check};
use polars::prelude::*;
use serde_json::{Value, json};

use crate::shared::queries::collected;
use crate::{Result, Scratch, UTILS};

/// Returns the built-ins with the groups of `utils`, found where its library and group files went.
fn utils() -> Result<Registry> {
    let scratch = Scratch::new()?;
    scratch.install("first/plugins/utils", UTILS)?;
    for entry in fs::read_dir(Path::new("../polaroid_utils/groups"))? {
        let path = entry?.path();
        let name = path
            .file_name()
            .ok_or("a group file has a name")?;
        let to = format!("first/plugins/utils/groups/{}", name.display());
        scratch.write(&to, fs::read(&path)?)?;
    }
    let found = scratch.find();
    let mut registry = Registry::new(blocks());
    for plugin in &found.plugins {
        registry.plugin(
            plugin.name(),
            plugin
                .groups()
                .to_vec(),
        );
    }
    Ok(registry)
}

/// Returns the pipeline of a `table` of `columns` read by a use `u` of `group` with `with`.
fn used(
    group: &str,
    columns: Value,
    with: Value,
) -> Result<Pipeline> {
    let document: Document = serde_json::from_value(json!({
        "polars": polars::VERSION,
        "nodes": [
            { "id": "rows", "block": "table", "args": { "rows": columns } },
            { "id": "u", "block": group, "inputs": ["rows/frame"], "with": with },
        ],
        "outputs": [],
    }))?;
    Ok(check(
        &document,
        &utils()?,
        &Kernels::default(),
        Path::new(""),
    ))
}

/// Returns each fault of `pipeline` as it prints.
fn faults(pipeline: &Pipeline) -> Vec<String> {
    pipeline
        .faults()
        .map(ToString::to_string)
        .collect()
}

/// Runs the output `output` of `u` as the runner does, and checks the same rows come in memory.
fn ran(
    pipeline: &Pipeline,
    output: &str,
) -> Result<DataFrame> {
    assert_eq!(faults(pipeline), Vec::<String>::new());
    let frame = FrameId::new("u".into(), output);
    let streamed = polaroid_run::collect(pipeline, std::slice::from_ref(&frame))?
        .pop()
        .ok_or("the run gives a frame")?;
    let plan = pipeline
        .plans(&[frame])
        .pop()
        .ok_or("a plan is asked")??;
    let in_memory = collected(plan, Engine::InMemory)?;
    assert!(
        in_memory.equals_missing(&streamed),
        "{in_memory} {streamed}"
    );
    Ok(streamed)
}

/// Returns the fault of running the output `output` of `u`, which the check did not find.
fn failed(
    pipeline: &Pipeline,
    output: &str,
) -> Result<Fault> {
    assert_eq!(faults(pipeline), Vec::<String>::new());
    let frame = FrameId::new("u".into(), output);
    polaroid_run::collect(pipeline, &[frame])
        .err()
        .ok_or_else(|| "the run fails".into())
}

/// Returns the rows at `output` of a use of `group` over `columns` with `with`.
fn rows(
    group: &str,
    columns: Value,
    with: Value,
    output: &str,
) -> Result<DataFrame> {
    ran(&used(group, columns, with)?, output)
}

/// Returns the whole numbers of the column `name` of `frame`.
fn numbers(
    frame: &DataFrame,
    name: &str,
) -> Result<Vec<i64>> {
    Ok(frame
        .column(name)?
        .i64()?
        .into_no_null_iter()
        .collect())
}

/// Returns the predicate of the node under `u` called `node`, as Polars reads it.
fn predicate(
    pipeline: &Pipeline,
    node: &str,
) -> Result<Expr> {
    let args = pipeline
        .node(
            &format!("u/{node}")
                .as_str()
                .into(),
        )
        .and_then(|node| node.args.clone())
        .ok_or("the node has args")?;
    let predicate = args
        .get("predicates")
        .or_else(|| args.get("exprs"))
        .and_then(|exprs| exprs.get(0))
        .ok_or("the node has an expression")?;
    Ok(serde_json::from_value(predicate.clone())?)
}

/// Returns the place of each row in a shuffle by `seed`, as the old blocks wrote it.
fn shuffled(seed: u64) -> Expr {
    int_range(lit(0), len(), 1, IDX_DTYPE).shuffle(Some(seed))
}
