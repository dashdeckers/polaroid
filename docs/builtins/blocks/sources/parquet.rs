//! `scan_parquet` of a file, a directory or a glob: rows, hive columns, a schema, Polars' faults.

use std::fs;
use std::path::Path;

use polaroid_builtins::ScanParquet;
use polaroid_core::{Block, FrameId};
use polars::prelude::*;
use serde_json::json;

use super::{faults, inside, names, scan, scanned};
use crate::core_tests::blocks::Scratch;
use crate::{Result, parquet, sorted};

#[test]
fn scan_parquet_reads_a_file_with_its_columns_and_rows() -> Result {
    let scratch = Scratch::new();
    let rows = df!("a" => [1i64, 2], "s" => ["x", "y"])?;
    let path = parquet(&scratch, "rows.parquet", rows.clone())?;
    assert_eq!(scanned("scan_parquet", json!({ "path": path }))?, rows);
    Ok(())
}

#[test]
fn reads_names_the_path_as_written_a_glob_included() -> Result {
    let block: ScanParquet = serde_json::from_value(json!({ "path": "trips/*.parquet" }))?;
    assert_eq!(block.reads(), [Path::new("trips/*.parquet")]);
    Ok(())
}

#[test]
fn hive_columns_come_for_a_single_directory_alone_as_in_python() -> Result {
    let scratch = Scratch::new();
    for vehicle in ["A", "B"] {
        let name = format!("data/vehicle={vehicle}/p.parquet");
        parquet(&scratch, &name, df!("a" => [1i64])?)?;
    }
    let read = sorted(
        scanned("scan_parquet", json!({ "path": inside(&scratch, "data") }))?,
        "vehicle",
    )?;
    let vehicles: Vec<Option<&str>> = read
        .column("vehicle")?
        .str()?
        .iter()
        .collect();
    assert_eq!(vehicles, [Some("A"), Some("B")]);
    // a file or a glob reads the columns of its files alone
    for path in [
        "data/vehicle=A/p.parquet",
        "data/*/*.parquet",
        "data/**/*.parquet",
    ] {
        let read = scanned("scan_parquet", json!({ "path": inside(&scratch, path) }))?;
        assert_eq!(names(&read), ["a"], "{path}");
    }
    Ok(())
}

#[test]
fn hive_enabled_turns_hive_columns_off_for_a_directory_and_on_for_a_file_or_a_glob() -> Result {
    let scratch = Scratch::new();
    parquet(&scratch, "data/day=2/p.parquet", df!("a" => [1i64])?)?;
    let off = json!({ "path": inside(&scratch, "data"), "hive": { "enabled": false } });
    assert_eq!(names(&scanned("scan_parquet", off)?), ["a"]);
    for path in [
        "data/day=2/p.parquet",
        "data/*/*.parquet",
    ] {
        let on = json!({ "path": inside(&scratch, path), "hive": { "enabled": true } });
        assert_eq!(names(&scanned("scan_parquet", on)?), ["a", "day"], "{path}");
    }
    Ok(())
}

#[test]
fn an_empty_directory_or_a_glob_of_no_files_is_a_fault_at_stage_columns() -> Result {
    let scratch = Scratch::new();
    fs::create_dir_all(
        scratch
            .0
            .join("empty"),
    )?;
    for path in ["empty", "empty/*.parquet"] {
        let found = faults("scan_parquet", json!({ "path": inside(&scratch, path) }))?.join("\n");
        assert!(
            found.starts_with("Columns scan: Polars cannot tell its columns")
                && found.contains("expanded paths were empty"),
            "{found}"
        );
    }
    Ok(())
}

#[test]
fn files_of_other_columns_pass_the_check_and_fail_at_the_run_without_each_file() -> Result {
    let scratch = Scratch::new();
    parquet(&scratch, "rows/one.parquet", df!("a" => [1i64, 2])?)?;
    parquet(
        &scratch,
        "rows/two.parquet",
        df!("a" => [3i64], "b" => ["x"])?,
    )?;
    let args = json!({ "path": inside(&scratch, "rows") });
    // the check reads the footer of the first file alone
    assert_eq!(faults("scan_parquet", args.clone())?, Vec::<String>::new());
    let failed = scanned("scan_parquet", args)
        .err()
        .ok_or("no failure")?
        .to_string();
    assert!(
        failed.contains("extra column in file outside of expected schema: b"),
        "{failed}"
    );
    Ok(())
}

#[test]
fn a_schema_given_writes_its_metadata_and_then_the_check_reads_no_file() -> Result {
    let scratch = Scratch::new();
    let gone = inside(&scratch, "gone.parquet");
    let schema = json!({ "fields": { "a": "Int64" }, "metadata": null });
    let pipeline = scan(
        "scan_parquet",
        json!({ "path": gone, "options": { "schema": schema } }),
    )?;
    assert_eq!(
        pipeline
            .faults()
            .next(),
        None
    );
    let columns = pipeline.columns(&FrameId::new("scan".into(), "frame"))?;
    assert_eq!(columns.get("a"), Some(&DataType::Int64));
    let unwritten = json!({ "fields": { "a": "Int64" } });
    let refused = faults(
        "scan_parquet",
        json!({ "path": gone, "options": { "schema": unwritten } }),
    )?;
    assert_eq!(
        refused,
        ["Args scan, at /options: `/schema`: missing field `metadata`"]
    );
    Ok(())
}
