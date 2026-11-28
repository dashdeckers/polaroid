//! The sources: scans over files the tests write into a scratch directory, and `table`.

mod csv;
mod directory;
mod each_file;
mod excel;
mod hive;
mod parquet;
mod table;

use std::path::Path;

use polaroid_core::{FrameId, Pipeline};
use polars::prelude::*;
use serde_json::{Value, json};

use crate::core_tests::blocks::Scratch;
use crate::pipelines::checked_in;
use crate::workbooks::workbook;
use crate::{Result, node, parquet, streamed};

/// Returns the pipeline of one node `scan` of the source `block` with `args`.
fn scan(
    block: &str,
    args: Value,
) -> Result<Pipeline> {
    scan_in(block, args, Path::new(""))
}

/// Returns the pipeline of one node `scan` of the source `block` with `args`, in `directory`.
fn scan_in(
    block: &str,
    args: Value,
    directory: &Path,
) -> Result<Pipeline> {
    let nodes = json!([node(
        "scan",
        block,
        json!([]),
        args
    )]);
    checked_in(nodes, directory)
}

/// Returns the rows of a node of the source `block` with `args`, streamed as a run does.
fn scanned(
    block: &str,
    args: Value,
) -> Result<DataFrame> {
    framed(&scan(block, args)?, "scan")
}

/// Returns the frame of the node `id` of `pipeline`, streamed as a run does.
fn framed(
    pipeline: &Pipeline,
    id: &str,
) -> Result<DataFrame> {
    let plan = pipeline
        .plans(&[FrameId::new(
            id.into(),
            "frame",
        )])
        .into_iter()
        .next()
        .ok_or("no plan")??;
    streamed(plan)
}

/// Returns the faults of a node of the source `block` with `args`, each after its stage.
fn scan_faults(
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

#[test]
fn a_relative_path_starts_at_the_pipelines_directory() -> Result {
    let scratch = Scratch::new();
    parquet(&scratch, "rows.parquet", df!("a" => [1i64])?)?;
    std::fs::write(
        scratch
            .0
            .join("rows.csv"),
        "a\n1\n",
    )?;
    workbook(&scratch, "rows.xlsx", &[("rows", json!([["a"], [1]]))])?;
    for (block, path) in [
        ("scan_parquet", "rows.parquet"),
        ("scan_csv", "rows.csv"),
        ("read_excel", "rows.xlsx"),
    ] {
        let pipeline = scan_in(block, json!({ "path": path }), &scratch.0)?;
        let read = framed(&pipeline, "scan")?;
        assert_eq!(
            read.column("a")?
                .len(),
            1,
            "{block}"
        );
    }
    Ok(())
}
