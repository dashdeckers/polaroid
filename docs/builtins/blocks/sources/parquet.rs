//! `scan_parquet` of a file, a directory or a glob: rows, a schema, Polars' faults.

use std::fs;
use std::path::PathBuf;

use polaroid_builtins::ScanParquet;
use polaroid_core::{Block, FrameId};
use polars::prelude::*;
use serde_json::json;

use super::{inside, scan, scan_faults, scanned};
use crate::core_tests::blocks::Scratch;
use crate::{Result, parquet};

#[test]
fn scan_parquet_reads_a_file_with_its_columns_and_rows() -> Result {
    let scratch = Scratch::new();
    let rows = df!("a" => [1i64, 2], "s" => ["x", "y"])?;
    let path = parquet(&scratch, "rows.parquet", rows.clone())?;
    assert_eq!(scanned("scan_parquet", json!({ "path": path }))?, rows);
    Ok(())
}

#[test]
fn reads_names_the_path_as_written_a_glob_included_and_whether_polars_reads_it_as_a_glob() -> Result
{
    for (glob, read) in [(true, true), (false, false)] {
        let args = json!({ "path": "trips/*.parquet", "glob": glob });
        let mut block: ScanParquet = serde_json::from_value(args)?;
        assert_eq!(
            block.reads(),
            [(&mut PathBuf::from("trips/*.parquet"), read)]
        );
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
        let found =
            scan_faults("scan_parquet", json!({ "path": inside(&scratch, path) }))?.join("\n");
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
    assert_eq!(
        scan_faults("scan_parquet", args.clone())?,
        Vec::<String>::new()
    );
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
fn a_schema_needs_its_metadata_and_then_its_columns_are_the_checks() -> Result {
    let scratch = Scratch::new();
    let gone = inside(&scratch, "gone.parquet");
    let schema = json!({ "fields": { "a": "Int32" }, "metadata": null });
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
    assert_eq!(columns.get("a"), Some(&DataType::Int32));
    // a file that does not match the schema fails at the run
    let path = parquet(&scratch, "rows.parquet", df!("a" => [1i64])?)?;
    let typed = json!({ "path": path, "options": { "schema": schema } });
    let failed = scanned("scan_parquet", typed)
        .err()
        .ok_or("no failure")?
        .to_string();
    assert!(
        failed.contains("data type mismatch for column a"),
        "{failed}"
    );
    let unwritten = json!({ "fields": { "a": "Int64" } });
    for (args, at) in [
        (
            json!({ "path": gone, "options": { "schema": unwritten } }),
            "/options",
        ),
        (
            json!({ "path": gone, "hive": { "schema": unwritten } }),
            "/hive",
        ),
    ] {
        let refused = format!("Args scan, at {at}: `/schema`: missing field `metadata`");
        assert_eq!(scan_faults("scan_parquet", args)?, [refused]);
    }
    Ok(())
}

#[test]
fn a_schema_and_a_glob_of_no_file_are_an_empty_frame_without_a_fault_as_in_python() -> Result {
    let scratch = Scratch::new();
    let schema = json!({ "fields": { "a": "Int64" }, "metadata": null });
    let args =
        json!({ "path": inside(&scratch, "nothere/*.parquet"), "options": { "schema": schema } });
    assert_eq!(
        scan_faults("scan_parquet", args.clone())?,
        Vec::<String>::new()
    );
    assert_eq!(
        scanned("scan_parquet", args)?,
        df!("a" => Vec::<i64>::new())?
    );
    Ok(())
}

#[test]
fn a_directory_of_two_extensions_is_a_fault_at_columns_or_at_plan_under_each_file() -> Result {
    let scratch = Scratch::new();
    parquet(&scratch, "mixed/a.parquet", df!("a" => [1i64])?)?;
    fs::write(
        scratch
            .0
            .join("mixed/b.csv"),
        "a\n1\n",
    )?;
    for (each_file, stage) in [
        (false, "Columns"),
        (true, "Plan"),
    ] {
        let args = json!({ "path": inside(&scratch, "mixed"), "each_file": each_file });
        let found = scan_faults("scan_parquet", args)?.join("\n");
        assert!(
            found.starts_with(stage)
                && found.contains("directory contained paths with different file extensions"),
            "{found}"
        );
    }
    Ok(())
}

#[test]
fn an_empty_file_is_skipped_when_polars_lists_a_directory() -> Result {
    let scratch = Scratch::new();
    parquet(&scratch, "rows/a.parquet", df!("a" => [1i64])?)?;
    fs::write(
        scratch
            .0
            .join("rows/b.parquet"),
        "",
    )?;
    for each_file in [false, true] {
        let args = json!({ "path": inside(&scratch, "rows"), "each_file": each_file });
        assert_eq!(scanned("scan_parquet", args)?, df!("a" => [1i64])?);
    }
    Ok(())
}
