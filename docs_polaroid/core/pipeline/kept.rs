//! Kept rows: the rows a caller gives `plans_with`, read in place of the plans above them.

use std::collections::HashMap;

use polars::prelude::{DataFrame, df};
use serde_json::json;

use super::{Result, collected_with, frame, rows};
use crate::blocks::calls;
use crate::check::{checked, node, set};

#[test]
fn a_kept_frame_is_read_from_its_rows_and_nothing_above_it_is_planned() -> Result {
    let top = node("top", "counts", json!(["rows/frame"]));
    let pipeline = checked(json!({ "nodes": [
        rows("rows"),
        set(top, "args", json!({ "name": "above a kept frame" })),
        node("after", "filter", json!(["top/left"])),
    ], "keep": ["top/left"] }))?;
    let kept = HashMap::from([(frame("top/left"), df!("n" => [7_i64, 8])?)]);
    let asked = ["after/frame", "top/left"];
    assert_eq!(
        collected_with(&pipeline, &asked, &kept),
        [Ok(vec![7, 8]), Ok(vec![7, 8])]
    );
    assert_eq!(calls("above a kept frame"), [0]);
    assert_eq!(
        collected_with(&pipeline, &["top/right"], &kept),
        [Ok(vec![1, 2, 3])]
    );
    assert_eq!(calls("above a kept frame"), [0, 3]);
    Ok(())
}

#[test]
fn rows_given_for_a_frame_that_nothing_asked_reads_or_for_no_frame_are_ignored() -> Result {
    let pipeline = checked(json!({ "nodes": [rows("rows"), rows("other")] }))?;
    let kept: HashMap<_, DataFrame> = HashMap::from([
        (frame("other/frame"), df!("n" => [9_i64])?),
        (frame("nope/frame"), df!("x" => ["no node"])?),
    ]);
    assert_eq!(
        collected_with(&pipeline, &["rows/frame"], &kept),
        [Ok(vec![1, 2, 3])]
    );
    Ok(())
}

#[test]
fn kept_rows_whose_columns_are_not_those_check_found_are_refused() -> Result {
    let two = set(
        node("rows", "rows", json!([])),
        "args",
        json!({ "columns": { "a": [1], "n": [2] } }),
    );
    let pipeline =
        checked(json!({ "nodes": [two, node("after", "filter", json!(["rows/frame"]))] }))?;
    for (rows, why) in [
        (
            df!("a" => [1_i64], "n" => [2.5])?,
            "schema dtypes differ at index 1 for column n: Float64 != Int64",
        ),
        (
            df!("n" => [2_i64], "a" => [1_i64])?,
            "schema names differ at index 0: n != a",
        ),
        (
            df!("a" => [1_i64])?,
            "schemas contained differing number of columns: 1 != 2",
        ),
    ] {
        let kept = HashMap::from([(frame("rows/frame"), rows)]);
        let refused = format!(
            "rows: the rows kept for 'rows/frame' differ from the check's, the kept rows first: {why}"
        );
        assert_eq!(
            collected_with(&pipeline, &["after/frame", "rows/frame"], &kept),
            [
                Err(refused.clone()),
                Err(refused)
            ]
        );
    }
    Ok(())
}
