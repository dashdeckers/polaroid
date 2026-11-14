//! The built-ins' tests: each one pins a rule of the handbook, and its name says the rule.

mod blocks;
mod characters;
mod filled;
mod promises;
mod python;
mod upgrade;

use std::error::Error;
use std::fs::{self, File};
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};

use polaroid_builtins::{Table, blocks};
use polaroid_core::registry::block;
use polaroid_core::{
    Block,
    Document,
    FrameId,
    Kernels,
    NodeId,
    Pipeline,
    Pointer,
    Refusal,
    Registry,
    Stage,
    caught,
    check,
};
use polars::prelude::{
    DataFrame,
    DataType,
    Engine,
    LazyFrame,
    OptFlags,
    ParquetWriter,
    SortMultipleOptions,
};
use serde::de::DeserializeOwned;
use serde_json::{Value, json};

use crate::core_tests::blocks::{Rows, Scan, Scratch, input};

/// The core's test blocks, read from their own files; these tests use only its sources of rows.
#[path = "../core"]
#[allow(dead_code, unused_imports)]
mod core_tests {
    pub mod blocks;
}

/// The result of a test: any error fails it.
type Result<T = ()> = std::result::Result<T, Box<dyn Error>>;

/// Returns a new path in the temporary directory; the core's `Scratch`, shared here, needs it.
fn temporary() -> PathBuf {
    static CALLS: AtomicUsize = AtomicUsize::new(0);
    let call = CALLS.fetch_add(1, Ordering::Relaxed);
    let file = format!("polaroid-builtins-{}-{call}.json", std::process::id());
    std::env::temp_dir().join(file)
}

/// Returns a registry of the built-ins and the tests' sources, as a program makes its own.
fn registry() -> Registry {
    Registry::new(
        blocks()
            .into_iter()
            .chain([
                block::<Rows, _, _>("rows"),
                block::<Scan, _, _>("scan"),
            ]),
    )
}

/// Returns the pipeline of `nodes`, checked with the built-in blocks, `rows` and `scan`.
fn checked(nodes: Value) -> Result<Pipeline> {
    let file = json!({ "polars": polars::VERSION, "nodes": nodes, "outputs": [] });
    let document: Document = serde_json::from_value(file)?;
    Ok(check(&document, &registry(), &Kernels::default()))
}

/// Returns a node `id` of `block` that reads `inputs`, with `args`.
fn node(
    id: &str,
    block: &str,
    inputs: Value,
    args: Value,
) -> Value {
    json!({ "id": id, "block": block, "inputs": inputs, "args": args })
}

/// Returns the nodes of `block` with `args` over a `table` of `rows`, named `rows` and `block`.
fn over(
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
fn faults_of(nodes: Value) -> Result<Vec<(Stage, Option<Pointer>, String)>> {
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
fn faults(
    rows: Value,
    block: &str,
    args: Value,
) -> Result<Vec<(Stage, Option<Pointer>, String)>> {
    faults_of(over(rows, block, args))
}

/// Returns the names of the columns the check finds for the node `block`, and its rows streamed.
fn run(nodes: Value) -> Result<(Vec<String>, Result<DataFrame>)> {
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
fn stopped(rows: Result<DataFrame>) -> Option<String> {
    let why = rows
        .err()?
        .to_string();
    why.lines()
        .next()
        .map(str::to_owned)
}

/// Collects `plan` with the streaming engine, as a run does, and turns a panic into an error.
fn streamed(plan: LazyFrame) -> Result<DataFrame> {
    let plans = vec![plan.logical_plan];
    let all = caught(|| {
        LazyFrame::collect_all_with_engine(plans, Engine::Streaming, OptFlags::default())
    })??;
    Ok(all
        .into_iter()
        .next()
        .ok_or("no rows")?)
}

/// Writes `rows` into the Parquet file `name` inside `scratch`, making its directories.
fn parquet(
    scratch: &Scratch,
    name: &str,
    mut rows: DataFrame,
) -> Result<PathBuf> {
    let path = scratch.0.join(name);
    if let Some(directory) = path.parent() {
        fs::create_dir_all(directory)?;
    }
    ParquetWriter::new(File::create(&path)?).finish(&mut rows)?;
    Ok(path)
}

/// Returns the rows that `block` makes of the rows of its inputs, streamed as a run does.
fn planned<B: Block<N>, const N: usize>(
    block: &B,
    rows: [&DataFrame; N],
) -> Result<DataFrame> {
    let [frame] = block
        .plan(rows.map(input))
        .map_err(|refusal| refusal.why)?;
    streamed(frame)
}

/// Returns the rows that the block of `args`, read by serde without `valid`, makes of `rows`.
fn read_and_planned<B: Block<N> + DeserializeOwned, const N: usize>(
    args: Value,
    rows: [&DataFrame; N],
) -> Result<DataFrame> {
    let block: B = serde_json::from_value(args)?;
    planned(&block, rows)
}

/// Returns the frame of a `table` whose `rows` are written as a file writes them.
fn table(rows: Value) -> Result<DataFrame> {
    read_and_planned::<Table, 0>(json!({ "rows": rows }), [])
}

/// Returns `rows` sorted by the column `by`, for a result whose rows have no promised order.
fn sorted(
    rows: DataFrame,
    by: &str,
) -> Result<DataFrame> {
    Ok(rows.sort([by], SortMultipleOptions::default())?)
}

/// Returns the refusal of the one-input block of `args`, if `valid` refuses them.
fn refused<B: Block + DeserializeOwned>(args: Value) -> Result<Option<Refusal>> {
    let block: B = serde_json::from_value(args)?;
    Ok(block.valid().err())
}

/// Returns the column `name` of `rows` as whole numbers.
fn numbers(
    rows: &DataFrame,
    name: &str,
) -> Result<Vec<i64>> {
    Ok(rows
        .column(name)?
        .cast(&DataType::Int64)?
        .i64()?
        .into_no_null_iter()
        .collect())
}

/// Returns the texts of the column `name` of `rows`, nulls left out.
fn texts(
    rows: &DataFrame,
    name: &str,
) -> Result<Vec<String>> {
    Ok(rows
        .column(name)?
        .str()?
        .iter()
        .flatten()
        .map(str::to_owned)
        .collect())
}

/// Returns the column `name` of `rows` as whole numbers, `None` where one is null.
fn numbers_or_nulls(
    rows: &DataFrame,
    name: &str,
) -> Result<Vec<Option<i64>>> {
    Ok(rows
        .column(name)?
        .cast(&DataType::Int64)?
        .i64()?
        .iter()
        .collect())
}
