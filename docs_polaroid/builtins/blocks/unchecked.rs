//! Beyond the check of a window block: an unsorted or null index, and Polars' own gaps.

use std::fs;

use polaroid_core::FrameId;
use polaroid_run::{Output, run as run_all};
use polars::prelude::{DataType, TimeUnit, col};
use serde_json::{Value, json};

use super::windows::{expr, nodes, windowed};
use crate::core_tests::blocks::Scratch;
use crate::run_tests::blocks::seen;
use crate::{Result, checked, node, numbers, run, stopped};

/// Returns the args of `block` over the index `t` that sum `n` in windows of two steps.
fn summed(block: &str) -> Result<Value> {
    let sum = expr(col("n").sum())?;
    let length = match block {
        "rolling" => "period",
        _ => "every",
    };
    let mut args = json!({ "index_column": { "Column": "t" }, "aggs": [sum] });
    args[length] = json!("2i");
    Ok(args)
}

/// Returns the nodes of `block` over two tables of `t` stacked by `concat`.
fn stacked(
    block: &str,
    first: Value,
    second: Value,
) -> Result<Value> {
    Ok(json!([
        node("first", "table", json!([]), json!({ "rows": first })),
        node("second", "table", json!([]), json!({ "rows": second })),
        node(
            "both",
            "concat",
            json!(["first/frame", "second/frame"]),
            json!({})
        ),
        node("block", block, json!(["both/frame"]), summed(block)?),
    ]))
}

#[test]
fn group_by_dynamic_without_keys_over_an_unsorted_index_stops_the_run() -> Result {
    let rows = json!({ "t": [3, 1, 2, 5, 4], "n": [1, 10, 100, 1000, 10000] });
    let args = summed("group_by_dynamic")?;
    let unsorted = stopped(windowed("group_by_dynamic", rows, json!([]), args));
    let why = "`t` goes down here: sort the frame by it before `group_by_dynamic`";
    assert_eq!(unsorted.as_deref(), Some(why));
    Ok(())
}

#[test]
fn a_window_block_over_two_sorted_frames_stacked_by_concat_stops_the_run_at_the_seam() -> Result {
    let first = json!({ "t": [0, 1, 2], "n": [1, 10, 100] });
    let second = json!({ "t": [0, 1, 2], "n": [1000, 10000, 100000] });
    for block in ["rolling", "group_by_dynamic"] {
        let seam = stopped(run(stacked(block, first.clone(), second.clone())?)?.1);
        let why = format!("`t` goes down here: sort the frame by it before `{block}`");
        assert_eq!(seam, Some(why));
    }
    Ok(())
}

#[test]
fn a_sorted_index_passes_polaroids_filter_with_its_rows_and_their_order_unchanged() -> Result {
    let first = json!({ "t": [0, 1, 2], "n": [1, 10, 100] });
    let later = json!({ "t": [3, 4, 5], "n": [1000, 10000, 100000] });
    let rolled = run(stacked("rolling", first, later)?)?.1?;
    assert_eq!(numbers(&rolled, "t")?, [0, 1, 2, 3, 4, 5]);
    assert_eq!(
        numbers(&rolled, "n")?,
        [
            1, 11, 110, 1100, 11000, 110000
        ]
    );
    let twice = json!({ "t": [0, 0, 1, 1, 2], "n": [1, 10, 100, 1000, 10000] });
    let args = summed("group_by_dynamic")?;
    let grouped = windowed("group_by_dynamic", twice, json!([]), args)?;
    assert_eq!(numbers(&grouped, "n")?, [1111, 10000]);
    Ok(())
}

#[test]
fn with_keys_polars_stops_on_an_index_unsorted_in_a_key_and_passes_one_sorted_in_each() -> Result {
    let rows =
        json!({ "t": [3, 1, 2, 5, 4], "k": [1, 1, 2, 2, 1], "n": [1, 10, 100, 1000, 10000] });
    for block in ["group_by_dynamic", "rolling"] {
        let mut keyed = summed(block)?;
        keyed["group_by"] = json!([{ "Column": "k" }]);
        let unsorted = stopped(windowed(block, rows.clone(), json!([]), keyed));
        assert_eq!(unsorted.as_deref(), Some("input data is not sorted"));
    }
    let within =
        json!({ "t": [2, 3, 0, 1, 4], "k": [1, 1, 2, 2, 2], "n": [1, 10, 100, 1000, 10000] });
    let mut keyed = summed("rolling")?;
    keyed["group_by"] = json!([{ "Column": "k" }]);
    let rolled = windowed("rolling", within, json!([]), keyed)?;
    assert_eq!(numbers(&rolled, "n")?, [1, 11, 100, 1100, 10000]);
    Ok(())
}

#[test]
fn a_null_in_the_index_of_a_window_block_stops_the_run_with_polars_text() -> Result {
    let rows = json!({ "t": [0, null, 2], "n": [1, 1, 1] });
    let stopped_by = stopped(windowed(
        "rolling",
        rows.clone(),
        json!([]),
        summed("rolling")?,
    ));
    let why = "null values in `rolling` not supported, fill nulls.";
    assert_eq!(stopped_by.as_deref(), Some(why));
    let dynamic = summed("group_by_dynamic")?;
    let stopped_by = stopped(windowed("group_by_dynamic", rows, json!([]), dynamic));
    let why = "null values in `group_by_dynamic` not supported, fill nulls.";
    assert_eq!(stopped_by.as_deref(), Some(why));
    Ok(())
}

#[test]
fn the_bounds_of_windows_over_dates_are_dates_at_the_check_and_datetimes_at_the_run() -> Result {
    let dates = json!([expr(
        col("t").cast(DataType::Date)
    )?]);
    let args = json!({ "index_column": { "Column": "t" }, "every": "1d", "aggs": [],
                       "include_boundaries": true });
    let nodes = nodes("group_by_dynamic", json!({ "t": [0, 1, 2] }), dates, args);
    let frame = FrameId::new("block".into(), "frame");
    let columns = checked(nodes.clone())?.columns(&frame)?;
    assert_eq!(columns.get("_lower_boundary"), Some(&DataType::Date));
    let bounded = run(nodes)?.1?;
    let microseconds = DataType::Datetime(TimeUnit::Microseconds, None);
    assert_eq!(
        bounded
            .column("_lower_boundary")?
            .dtype(),
        &microseconds
    );
    Ok(())
}

#[test]
fn a_part_read_by_a_window_block_and_by_a_writer_is_computed_once() -> Result {
    let scratch = Scratch::new();
    let pipeline = scratch
        .0
        .join("plant.json");
    fs::write(&pipeline, "{}")?;
    let output = Output::open(
        &scratch
            .0
            .join("out"),
        &pipeline,
    )?;
    let rows = json!({ "t": [0, 1, 2], "n": [1, 10, 100] });
    let nodes = json!([
        node("rows", "table", json!([]), json!({ "rows": rows })),
        node(
            "tally",
            "tally",
            json!(["rows/frame"]),
            json!({ "name": "windowed" })
        ),
        node(
            "write",
            "write_csv",
            json!(["tally/frame"]),
            json!({ "path": "rows.csv" })
        ),
        node(
            "block",
            "rolling",
            json!(["tally/frame"]),
            summed("rolling")?
        ),
        node(
            "sums",
            "write_csv",
            json!(["block/frame"]),
            json!({ "path": "sums.csv" })
        ),
    ]);
    run_all(&checked(nodes)?, &["write".into(), "sums".into()], &output)?;
    assert_eq!(
        seen("windowed")
            .iter()
            .sum::<usize>(),
        3
    );
    Ok(())
}
