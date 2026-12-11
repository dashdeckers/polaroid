//! `utils.one_of` and `utils.pick`: the rows that hold one of some values, and those of one value.

use polaroid_core::Stage;
use polars::prelude::*;
use serde_json::{Value, json};

use super::{failed, faults, numbers, predicate, rows, used};
use crate::Result;

/// Returns four rows: text in `s`, with `x` twice, and whole numbers in `n`.
fn four() -> Value {
    json!({ "s": ["x", "y", "z", "x"], "n": [1, 2, 3, 4] })
}

/// Returns the values in `picked` of a use of `utils.pick` over three rows, given `with`.
fn picked(with: Value) -> Result<Vec<Option<bool>>> {
    let three = json!({ "s": ["x", "y", "z"], "n": [1, 2, 3] });
    let marked = rows("utils.pick", three, with, "frame")?;
    Ok(marked
        .column("picked")?
        .bool()?
        .iter()
        .collect())
}

#[test]
fn utils_one_of_keeps_the_rows_that_hold_one_of_its_values() -> Result {
    let kept = |with: Value| -> Result<Vec<i64>> {
        numbers(&rows("utils.one_of", four(), with, "frame")?, "n")
    };
    assert_eq!(
        kept(json!({ "column": "s", "values": ["x", "z"] }))?,
        [1, 3, 4]
    );
    assert_eq!(kept(json!({ "column": "n", "values": [2, 3] }))?, [2, 3]);
    assert_eq!(
        kept(json!({ "column": "s", "values": [], "enabled": false }))?,
        [1, 2, 3, 4]
    );
    Ok(())
}

#[test]
fn utils_one_of_with_no_values_keeps_no_row_and_without_values_is_a_fault() -> Result {
    let none = rows(
        "utils.one_of",
        four(),
        json!({ "column": "s", "values": [] }),
        "frame",
    )?;
    assert_eq!(none.height(), 0);
    let pipeline = used("utils.one_of", four(), json!({ "column": "s" }))?;
    assert_eq!(
        faults(&pipeline)
            .first()
            .map(String::as_str),
        Some("u: `utils.one_of` takes `values`, which is not given")
    );
    Ok(())
}

#[test]
fn utils_one_of_of_a_column_that_is_not_there_or_holds_numbers_is_a_fault_of_polars_at_the_check()
-> Result {
    let fault = |with: Value| -> Result<Option<String>> {
        let pipeline = used("utils.one_of", four(), with)?;
        Ok(faults(&pipeline)
            .first()
            .and_then(|fault| fault.lines().next())
            .map(str::to_owned))
    };
    let missing = "u/kept: Polars cannot tell its columns: not found: unable to find column \"nope\"; \
                   valid columns: [\"s\", \"n\"]";
    assert_eq!(
        fault(json!({ "column": "nope", "values": ["x"] }))?.as_deref(),
        Some(missing)
    );
    let numbers = "u/kept: Polars cannot tell its columns: 'is_in' cannot check for List(String) \
                   values in Int64 data";
    assert_eq!(
        fault(json!({ "column": "n", "values": ["1"] }))?.as_deref(),
        Some(numbers)
    );
    Ok(())
}

#[test]
fn utils_pick_marks_the_rows_of_its_value_and_keeps_every_row() -> Result {
    let marks = |marks: [bool; 3]| {
        marks
            .map(Some)
            .to_vec()
    };
    assert_eq!(
        picked(json!({ "column": "s", "value": "y" }))?,
        marks([false, true, false])
    );
    assert_eq!(
        picked(json!({ "column": "n", "value": "3" }))?,
        marks([false, false, true])
    );
    let pipeline = used("utils.pick", four(), json!({ "column": "s", "value": "y" }))?;
    let plain = col("s")
        .cast(DataType::String)
        .eq(lit("y"))
        .alias("picked");
    assert_eq!(predicate(&pipeline, "marked")?, plain);
    Ok(())
}

#[test]
fn utils_pick_given_null_marks_no_row_and_without_a_value_is_a_fault() -> Result {
    assert_eq!(
        picked(json!({ "column": "s", "value": null }))?,
        [None, None, None]
    );
    let pipeline = used("utils.pick", four(), json!({ "column": "s" }))?;
    assert_eq!(
        faults(&pipeline)
            .first()
            .map(String::as_str),
        Some("u: `utils.pick` takes `value`, which is not given")
    );
    Ok(())
}

#[test]
fn utils_pick_given_a_number_passes_the_check_and_fails_the_run() -> Result {
    let pipeline = used("utils.pick", four(), json!({ "column": "n", "value": 3 }))?;
    let fault = failed(&pipeline, "frame")?;
    assert_eq!(fault.stage, Stage::Run);
    assert_eq!(fault.why, "cannot compare string with numeric type (i32)");
    Ok(())
}

#[test]
fn utils_pick_switched_off_adds_no_column_picked() -> Result {
    let three = json!({ "s": ["x", "y", "z"] });
    let off = rows(
        "utils.pick",
        three,
        json!({ "column": "s", "value": "y", "enabled": false }),
        "frame",
    )?;
    assert_eq!(off.get_column_names(), ["s"]);
    Ok(())
}
