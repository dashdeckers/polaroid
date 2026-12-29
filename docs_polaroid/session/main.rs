//! The session's tests: each one pins a rule of the handbook, and its name says the rule.

mod changes;
mod draws;
mod faults;
mod files;
mod preview;
mod without;

use std::collections::HashMap;
use std::error::Error;
use std::fs::{self, File};
use std::io;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicI64, AtomicUsize, Ordering};
use std::time::{Duration, SystemTime};

use polaroid_core::registry::block;
use polaroid_core::{Block, Document, FrameId, Input, Kernels, Pipeline, Refusal, Registry, check};
use polaroid_session::Session;
use polars::prelude::*;
use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::{Value, json};

use crate::core_tests::blocks::{Filter, Join, Rows, Scan, Split};
use crate::run_tests::blocks::{Tally, seen};

/// The core's test blocks, read from their own files; the session's tests use only some of them.
#[path = "../core"]
#[allow(
    dead_code,
    unused_imports,
    reason = "the tests here use only some of them"
)]
mod core_tests {
    pub mod blocks;
}

/// The runner's test blocks, read from their own files, with `tally`, which counts what passes.
#[path = "../run"]
#[allow(
    dead_code,
    unused_imports,
    reason = "the tests here use only some of them"
)]
mod run_tests {
    pub mod blocks;
}

/// The result of a test: any error fails it.
type Result<T = ()> = std::result::Result<T, Box<dyn Error>>;

/// Hands its frame on with a column `m` beside `n`; it takes the args of a `tally`.
#[derive(Deserialize, JsonSchema)]
pub struct Widen {
    pub name: String,
}

/// Makes one column for each entry of `columns`, in the order the file writes them.
#[derive(Deserialize, JsonSchema)]
pub struct Ordered {
    pub columns: serde_json::Map<String, Value>,
}

/// Hands on the first column of its frame, whatever its name, as `n`.
#[derive(Deserialize, JsonSchema)]
pub struct First {}

/// Adds a hundred times the count of its plans to `n`, so each plan draws anew, as an unseeded sample would.
#[derive(Deserialize, JsonSchema)]
pub struct Drawn {}

impl Block<0, 1> for Ordered {
    const INPUTS: [&'static str; 0] = [];
    const OUTPUTS: [&'static str; 1] = ["frame"];

    fn plan(
        &self,
        _: [Input; 0],
    ) -> std::result::Result<[LazyFrame; 1], Refusal> {
        let columns = self
            .columns
            .iter()
            .map(|(name, values)| {
                let values: Vec<i64> = serde_json::from_value(values.clone())
                    .map_err(|e| Refusal::at("/columns", e.to_string()))?;
                Ok(Column::new(name.into(), values))
            })
            .collect::<std::result::Result<Vec<Column>, Refusal>>()?;
        Ok([DataFrame::new_infer_height(columns)?.lazy()])
    }
}

impl Block for First {
    const INPUTS: [&'static str; 1] = ["frame"];
    const OUTPUTS: [&'static str; 1] = ["frame"];

    fn plan(
        &self,
        [input]: [Input; 1],
    ) -> std::result::Result<[LazyFrame; 1], Refusal> {
        let Some(first) = input
            .columns
            .iter_names()
            .next()
        else {
            return Err(Refusal::of("the frame has no column"));
        };
        Ok([input
            .frame
            .select([col(first.clone()).alias("n")])])
    }
}

impl Block for Drawn {
    const INPUTS: [&'static str; 1] = ["frame"];
    const OUTPUTS: [&'static str; 1] = ["frame"];

    fn plan(
        &self,
        [input]: [Input; 1],
    ) -> std::result::Result<[LazyFrame; 1], Refusal> {
        static DRAWS: AtomicI64 = AtomicI64::new(0);
        let draw = DRAWS.fetch_add(1, Ordering::Relaxed) + 1;
        Ok([input
            .frame
            .with_column(col("n") + lit(draw * 100))])
    }
}

impl Block for Widen {
    const INPUTS: [&'static str; 1] = ["frame"];
    const OUTPUTS: [&'static str; 1] = ["frame"];

    fn plan(
        &self,
        [input]: [Input; 1],
    ) -> std::result::Result<[LazyFrame; 1], Refusal> {
        Ok([input
            .frame
            .with_column(col("n").alias("m"))])
    }
}

/// Returns a new path in the temporary directory, a different one on every call; `Scratch` uses it.
fn temporary() -> PathBuf {
    static CALLS: AtomicUsize = AtomicUsize::new(0);
    let call = CALLS.fetch_add(1, Ordering::Relaxed);
    let file = format!("polaroid-session-{}-{call}.json", std::process::id());
    std::env::temp_dir().join(file)
}

/// Returns a registry of the test blocks the session's tests use, with `step` as a `tally`.
fn registry() -> Registry {
    Registry::new([
        block::<Rows, _, _>("rows"),
        block::<Scan, _, _>("scan"),
        block::<Filter, _, _>("filter"),
        block::<Join, _, _>("join"),
        block::<Split, _, _>("split"),
        block::<Tally, _, _>("tally"),
        block::<Tally, _, _>("step"),
        block::<Ordered, _, _>("ordered"),
        block::<First, _, _>("first"),
        block::<Drawn, _, _>("drawn"),
    ])
}

/// Returns the pipeline of the file `fields` checked in `directory`.
fn checked(
    fields: Value,
    directory: &Path,
) -> Result<Pipeline> {
    checked_with(fields, directory, &registry(), &Kernels::default())
}

/// Returns the pipeline of the file `fields` checked in `directory` with `registry` and `kernels`.
fn checked_with(
    fields: Value,
    directory: &Path,
    registry: &Registry,
    kernels: &Kernels,
) -> Result<Pipeline> {
    let mut file = json!({ "polars": polars::VERSION });
    if let (Some(file), Some(fields)) = (file.as_object_mut(), fields.as_object()) {
        file.extend(fields.clone());
    }
    let document: Document = serde_json::from_value(file)?;
    let pipeline = check(&document, registry, kernels, Some(directory));
    if let Some(fault) = pipeline
        .faults()
        .next()
    {
        return Err(fault
            .why
            .clone()
            .into());
    }
    Ok(pipeline)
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

/// Returns a node `id` that reads the CSV file `path`, with one column `n`.
fn scan(
    id: &str,
    path: &str,
) -> Value {
    node(id, "scan", json!([]), json!({ "path": path }))
}

/// Returns a `tally` `id` called `name` that reads `input`.
fn tally(
    id: &str,
    input: &str,
    name: &str,
) -> Value {
    node(id, "tally", json!([input]), json!({ "name": name }))
}

/// Returns a filter `id` of `input` that keeps the rows where `predicate` is true.
fn filter(
    id: &str,
    input: &str,
    predicate: Expr,
) -> Result<Value> {
    let predicates = json!([serde_json::to_value(
        predicate
    )?]);
    Ok(node(
        id,
        "filter",
        json!([input]),
        json!({ "predicates": predicates }),
    ))
}

/// Returns the frame written `node/output`.
fn frame(text: &str) -> Result<FrameId> {
    Ok(FrameId::try_from(text.to_owned())?)
}

/// Writes `text` into the file at `path`, modified at the minute `minute` of an hour long past.
fn put(
    path: &Path,
    text: &str,
    minute: u64,
) -> io::Result<()> {
    fs::write(path, text)?;
    touch(path, minute)
}

/// Sets the modified time of the file at `path` to the minute `minute` of an hour long past.
fn touch(
    path: &Path,
    minute: u64,
) -> io::Result<()> {
    modified(
        path,
        SystemTime::UNIX_EPOCH + Duration::from_secs(1_000_000_000 + minute * 60),
    )
}

/// Sets the modified time of the file at `path` to `time`.
fn modified(
    path: &Path,
    time: SystemTime,
) -> io::Result<()> {
    File::options()
        .write(true)
        .open(path)?
        .set_modified(time)
}

/// Returns the numbers in the column `n` of `rows`.
fn numbers(rows: &DataFrame) -> Result<Vec<i64>> {
    Ok(rows
        .column("n")?
        .i64()?
        .into_no_null_iter()
        .collect())
}

/// Previews `frames` of `pipeline` in `session`: the numbers of each, or the first fault.
fn previewed(
    session: &mut Session,
    pipeline: &Pipeline,
    frames: &[&str],
) -> Result<Vec<Vec<i64>>> {
    let frames = frames
        .iter()
        .map(|text| frame(text))
        .collect::<Result<Vec<FrameId>>>()?;
    let (answers, _) = session.preview(pipeline, &frames, &HashMap::new());
    answers
        .into_iter()
        .map(|answer| numbers(&answer?))
        .collect()
}

/// Returns the sum of the rows the tally `name` saw pass.
fn passed(name: &str) -> usize {
    seen(name)
        .iter()
        .sum()
}
