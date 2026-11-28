//! Two promises of every built-in block, each checked on a small pipeline in which it works.

mod fixtures;

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

use polaroid_builtins::blocks;
use polaroid_core::{FrameId, Registry};
use polars::prelude::*;
use serde_json::{Value, json};

use self::fixtures::{block, fixtures};
use crate::core_tests::blocks::Scratch;
use crate::workbooks::workbook;
use crate::{Result, checked, node, parquet, streamed, temporary};

/// Returns the columns the check of `nodes` found for `block/frame`, and those of its rows.
fn columns(nodes: Value) -> Result<(SchemaRef, SchemaRef)> {
    let pipeline = checked(nodes)?;
    let frame = FrameId::new("block".into(), "frame");
    let plan = pipeline
        .plans(std::slice::from_ref(&frame))
        .into_iter()
        .next()
        .ok_or("no plan")??;
    let rows = streamed(plan)?;
    Ok((
        pipeline.columns(&frame)?,
        rows.schema()
            .clone(),
    ))
}

#[test]
fn every_built_in_block_that_makes_a_frame_has_a_fixture() -> Result {
    // `input` and `output` are the core's own, in every registry
    let core: Vec<&str> = Registry::new(Vec::new())
        .names()
        .collect();
    let registry = Registry::new(blocks());
    let built_in: BTreeSet<&str> = registry
        .names()
        .filter(|name| !core.contains(name))
        .filter(|name| {
            registry
                .ports(name)
                .is_some_and(|(_, outputs)| !outputs.is_empty())
        })
        .collect();
    let fixtures = fixtures(&Value::Null, Path::new(""))?;
    let fixed: BTreeSet<&str> = fixtures
        .iter()
        .map(block)
        .collect();
    let unmatched: Vec<&&str> = built_in
        .symmetric_difference(&fixed)
        .collect();
    assert!(
        unmatched.is_empty(),
        "a block without a fixture, or the reverse: {unmatched:?}"
    );
    Ok(())
}

#[test]
fn the_columns_of_a_check_are_the_columns_of_a_run() -> Result {
    let rows = node(
        "rows",
        "table",
        json!([]),
        json!({ "rows": {
            "n": [3, 1, 2, 2],
            "s": ["a", "b", null, "d"],
            "flag": [true, null, false, true],
        } }),
    );
    let scratch = Scratch::new();
    parquet(&scratch, "rows.parquet", df!("n" => [3i64, 1, 2, 2])?)?;
    parquet(&scratch, "parts/one.parquet", df!("n" => [3i64, 1])?)?;
    parquet(
        &scratch,
        "parts/two.parquet",
        df!("n" => [2i64, 2], "s" => ["x", "y"])?,
    )?;
    fs::write(
        scratch
            .0
            .join("rows.csv"),
        "n\n3\n1\n2\n2\n",
    )?;
    workbook(
        &scratch,
        "rows.xlsx",
        &[("rows", json!([["n"], [3], [1], [2], [2]]))],
    )?;
    for nodes in fixtures(&rows, &scratch.0)? {
        let block = block(&nodes).to_owned();
        let (found, ran) = columns(nodes).map_err(|error| format!("{block}: {error}"))?;
        assert_eq!(found, ran, "{block}");
    }
    Ok(())
}

/// Writes `rows` into the Parquet file `name`, every byte between `PAR1` and its footer 255.
fn corrupted(
    scratch: &Scratch,
    name: &str,
    rows: DataFrame,
) -> Result {
    let path = parquet(scratch, name, rows)?;
    let mut bytes = fs::read(&path)?;
    let end = bytes
        .len()
        .checked_sub(8)
        .ok_or("no footer")?;
    let length = bytes
        .get(end..end + 4)
        .ok_or("no footer")?
        .try_into()?;
    let footer = usize::try_from(u32::from_le_bytes(length))?;
    let start = end
        .checked_sub(footer)
        .ok_or("no rows")?;
    bytes
        .get_mut(4..start)
        .ok_or("no rows")?
        .fill(255);
    fs::write(&path, bytes)?;
    Ok(())
}

/// Writes a CSV file and a workbook whose `n` is `x` and `m` a number, and broken Parquet files.
fn broken(scratch: &Scratch) -> Result {
    fs::write(
        scratch
            .0
            .join("rows.csv"),
        "n,m\nx,1\n",
    )?;
    workbook(
        scratch,
        "rows.xlsx",
        &[("rows", json!([["n", "m"], ["x", 1]]))],
    )?;
    corrupted(scratch, "rows.parquet", df!("n" => [3i64, 1])?)?;
    corrupted(scratch, "parts/one.parquet", df!("n" => [3i64, 1])?)?;
    corrupted(
        scratch,
        "parts/two.parquet",
        df!("n" => [2i64, 2], "s" => ["x", "y"])?,
    )
}

#[test]
fn a_check_reads_no_rows_so_every_block_checks_over_a_file_whose_rows_cannot_be_read() -> Result {
    let scratch = Scratch::new();
    broken(&scratch)?;
    let gone = json!({ "path": temporary().with_extension("csv") });
    let scan = node("rows", "scan", json!([]), gone);
    for nodes in fixtures(&scan, &scratch.0)? {
        let block = block(&nodes).to_owned();
        assert_eq!(
            checked(nodes)?
                .faults()
                .next(),
            None,
            "{block}"
        );
    }
    // the file not there and each file of broken rows fail as soon as their rows are read
    let file = |name: &str| scratch.0.join(name);
    let parquet = json!({ "path": file("rows.parquet") });
    let parts = json!({ "path": file("parts"), "each_file": true });
    let csv = json!({ "path": file("rows.csv"), "schema_overrides": { "n": "Int64" } });
    // a CSV column the node leaves untyped is text, though its one value is a number
    let csv = node("rows", "scan_csv", json!([]), csv);
    let excel = json!({ "path": file("rows.xlsx"), "schema_overrides": { "n": "Int64" } });
    let rows = FrameId::new("rows".into(), "frame");
    let header = checked(json!([csv.clone()]))?.columns(&rows)?;
    assert_eq!(header.get("m"), Some(&DataType::String));
    for source in [
        scan,
        node("rows", "scan_parquet", json!([]), parquet),
        node("rows", "scan_parquet", json!([]), parts),
        csv,
        node("rows", "read_excel", json!([]), excel),
    ] {
        let plan = checked(json!([source]))?
            .plans(&[FrameId::new(
                "rows".into(),
                "frame",
            )])
            .into_iter()
            .next()
            .ok_or("no plan")??;
        assert!(streamed(plan).is_err());
    }
    Ok(())
}
