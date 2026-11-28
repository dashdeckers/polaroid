//! The built-ins' tests: each one pins a rule of the handbook, and its name says the rule.

mod blocks;
mod characters;
mod filled;
mod methods;
mod pipelines;
mod promises;
mod python;
mod upgrade;
mod workbooks;

use std::error::Error;
use std::fs::{self, File};
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};

use polaroid_builtins::{Table, blocks};
use polaroid_core::registry::block;
use polaroid_core::{Block, Refusal, Registry};
use polars::prelude::{DataFrame, DataType, ParquetWriter, SortMultipleOptions};
use serde::de::DeserializeOwned;
use serde_json::{Value, json};

use crate::core_tests::blocks::{Rows, Scan, Scratch, input};
use crate::pipelines::{checked, faults, faults_of, node, over, run, stopped, streamed};

/// The core's test blocks, read from their own files; these tests use only its sources of rows.
#[path = "../core"]
#[allow(
    dead_code,
    unused_imports,
    reason = "the tests here use only some of them"
)]
mod core_tests {
    pub mod blocks;
}

/// The runner's test blocks, read from their own files; these tests use only its `tally`.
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

/// Returns a new path in the temporary directory; the core's `Scratch`, shared here, needs it.
fn temporary() -> PathBuf {
    static CALLS: AtomicUsize = AtomicUsize::new(0);
    let call = CALLS.fetch_add(1, Ordering::Relaxed);
    let file = format!("polaroid-builtins-{}-{call}.json", std::process::id());
    std::env::temp_dir().join(file)
}

/// Returns a registry of the built-ins, the tests' sources and `tally`, as a program makes its own.
fn registry() -> Registry {
    Registry::new(
        blocks()
            .into_iter()
            .chain([
                block::<Rows, _, _>("rows"),
                block::<Scan, _, _>("scan"),
                block::<run_tests::blocks::Tally, _, _>("tally"),
            ]),
    )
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
