//! The sources: scans over files the tests write into a scratch directory, and `table`.

mod csv;
mod each_file;
mod hive;
mod parquet;
mod table;

use std::path::{Component, Path, PathBuf};

use polaroid_core::{FrameId, Pipeline};
use polars::prelude::*;
use serde_json::{Value, json};

use crate::core_tests::blocks::Scratch;
use crate::{Result, checked, node, parquet, streamed};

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

/// Returns `path` relative to the working directory, by going up to the root and down again.
fn relative(path: &Path) -> Result<PathBuf> {
    let normal = |part: &Component| matches!(part, Component::Normal(_));
    let up = std::env::current_dir()?
        .components()
        .filter(normal)
        .map(|_| "..")
        .collect::<PathBuf>();
    Ok(up.join(
        path.components()
            .filter(normal)
            .collect::<PathBuf>(),
    ))
}

#[test]
fn a_relative_path_is_taken_from_the_working_directory() -> Result {
    let scratch = Scratch::new();
    let file = parquet(&scratch, "rows.parquet", df!("a" => [1i64])?)?;
    let csv = scratch
        .0
        .join("rows.csv");
    std::fs::write(&csv, "a\n1\n")?;
    for (block, path) in [
        ("scan_parquet", relative(&file)?),
        ("scan_csv", relative(&csv)?),
    ] {
        let read = scanned(block, json!({ "path": path }))?;
        assert_eq!(
            read.column("a")?
                .len(),
            1,
            "{block}"
        );
    }
    Ok(())
}
