//! `write`: called once with all its rows, also none, and never when the data above it failed.

use std::fs;

use polaroid_run::{Mode, run};
use polars::prelude::col;
use serde_json::json;

use crate::blocks::seen;
use crate::{Result, checked, node, place, put, rows, text};

#[test]
fn write_is_called_once_with_all_its_rows_also_when_there_are_none() -> Result {
    let (_scratch, output) = place()?;
    let many = serde_json::to_value(col("n").gt(5))?;
    let pipeline = checked(json!([
        rows("rows", &[1, 2]),
        node(
            "none",
            "filter",
            json!(["rows/frame"]),
            json!({ "predicates": [many] })
        ),
        node(
            "write",
            "noted",
            json!(["none/frame"]),
            json!({ "path": "none.csv", "name": "none" })
        ),
        node(
            "all",
            "noted",
            json!(["rows/frame"]),
            json!({ "path": "all.csv", "name": "all" })
        ),
        node(
            "each",
            "write_each",
            json!(["none/frame"]),
            json!({ "directory": "each" })
        ),
    ]))?;
    let writers = [
        "write".into(),
        "all".into(),
        "each".into(),
    ];
    run(&pipeline, &[], &writers, &output, Mode::Swap)?;
    assert_eq!((seen("none"), seen("all")), (vec![0], vec![2]));
    let at = |name: &str| {
        output
            .directory()
            .join(name)
    };
    assert_eq!(text(&at("none.csv")), Some("n\n".to_owned()));
    assert_eq!(fs::read_dir(at("each"))?.count(), 0);
    Ok(())
}

#[test]
fn write_is_never_called_when_the_data_above_it_failed() -> Result {
    let (scratch, output) = place()?;
    let target = output
        .directory()
        .join("rows.csv");
    put(&target, "old")?;
    let missing = scratch
        .0
        .join("missing.csv");
    let pipeline = checked(json!([
        node("file", "scan", json!([]), json!({ "path": missing })),
        node(
            "write",
            "write_csv",
            json!(["file/frame"]),
            json!({ "path": "rows.csv" })
        ),
    ]))?;
    let ran = run(&pipeline, &[], &["write".into()], &output, Mode::Direct);
    assert!(ran.is_err());
    // in direct mode a `write` would have replaced the old file first
    assert_eq!(text(&target), Some("old".to_owned()));
    Ok(())
}
