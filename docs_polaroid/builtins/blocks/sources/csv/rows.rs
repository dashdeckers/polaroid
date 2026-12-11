//! `scan_csv`'s rows: those skipped before and after the header, those that do not parse, none.

use polaroid_core::FrameId;
use polars::prelude::*;
use serde_json::json;

use super::{csv, texts};
use crate::blocks::sources::{scan, scan_faults, scanned};
use crate::core_tests::blocks::Scratch;
use crate::{Result, numbers_or_nulls};

#[test]
fn the_fields_of_rows_left_out_read_as_their_defaults_written_out() -> Result {
    let scratch = Scratch::new();
    let path = csv(&scratch, "cases.csv", "a,b\n1,x\n2,y\n")?;
    let defaults = json!({
        "path": path,
        "skip_rows": 0,
        "skip_lines": 0,
        "skip_rows_after_header": 0,
        "ignore_errors": false,
        "raise_if_empty": true,
    });
    let read = scanned("scan_csv", json!({ "path": path }))?;
    assert_eq!(read, df!("a" => ["1", "2"], "b" => ["x", "y"])?);
    assert_eq!(scanned("scan_csv", defaults)?, read);
    Ok(())
}

#[test]
fn skip_rows_keeps_a_quoted_line_break_in_its_row_where_skip_lines_cuts_at_every_one() -> Result {
    let scratch = Scratch::new();
    let path = csv(&scratch, "cases.csv", "\"made\nby\"\na,b\n1,x\n")?;
    let rows = scanned("scan_csv", json!({ "path": path, "skip_rows": 1 }))?;
    let lines = scanned("scan_csv", json!({ "path": path, "skip_lines": 2 }))?;
    assert_eq!(rows, df!("a" => ["1"], "b" => ["x"])?);
    assert_eq!(lines, rows);
    Ok(())
}

#[test]
fn skip_rows_after_header_skips_the_rows_below_the_header() -> Result {
    let scratch = Scratch::new();
    let path = csv(&scratch, "cases.csv", "a\nunit\n1\n2\n")?;
    let read = scanned(
        "scan_csv",
        json!({ "path": path, "skip_rows_after_header": 1 }),
    )?;
    assert_eq!(texts(&read, "a")?, [Some("1"), Some("2")]);
    Ok(())
}

#[test]
fn ignore_errors_reads_a_value_that_does_not_parse_as_its_type_as_null() -> Result {
    let scratch = Scratch::new();
    let path = csv(&scratch, "cases.csv", "a\n1\nx\n3\n")?;
    let types = json!({ "a": "Int64" });
    let args = json!({ "path": path, "schema_overrides": types, "ignore_errors": true });
    let read = scanned("scan_csv", args)?;
    assert_eq!(numbers_or_nulls(&read, "a")?, [Some(1), None, Some(3)]);
    Ok(())
}

#[test]
fn raise_if_empty_off_reads_an_empty_file_as_a_frame_of_no_columns() -> Result {
    let scratch = Scratch::new();
    let path = csv(&scratch, "empty.csv", "")?;
    let args = json!({ "path": path, "raise_if_empty": false });
    assert_eq!(scan_faults("scan_csv", args.clone())?, Vec::<String>::new());
    let columns = scan("scan_csv", args.clone())?.columns(&FrameId::new("scan".into(), "frame"))?;
    assert_eq!(columns.len(), 0);
    assert_eq!(scanned("scan_csv", args)?.shape(), (0, 0));
    Ok(())
}
