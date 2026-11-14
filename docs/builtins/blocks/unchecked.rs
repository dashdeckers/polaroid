//! Beyond the check of a window block: an unsorted or null index, and Polars' own gaps.

use polaroid_core::FrameId;
use polars::prelude::{DataType, TimeUnit, col};
use serde_json::{Value, json};

use super::windows::{expr, nodes, windowed};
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

#[test]
fn group_by_dynamic_without_keys_over_an_unsorted_index_gives_wrong_rows_without_a_word() -> Result
{
    let rows =
        json!({ "t": [3, 1, 2, 5, 4], "k": [1, 1, 2, 2, 1], "n": [1, 10, 100, 1000, 10000] });
    let args = summed("group_by_dynamic")?;
    let grouped = windowed("group_by_dynamic", rows.clone(), json!([]), args.clone())?;
    // the windows from 0, 2 and 4 hold 10, 101 and 11000; streamed, Polars never checks the order
    assert_eq!(numbers(&grouped, "t")?, [2, 4]);
    assert_eq!(numbers(&grouped, "n")?, [111, 11000]);
    // with keys, Polars checks the order within each key and stops, in both blocks
    for (block, mut keyed) in [
        ("group_by_dynamic", args),
        ("rolling", summed("rolling")?),
    ] {
        keyed["group_by"] = json!([{ "Column": "k" }]);
        let unsorted = stopped(windowed(block, rows.clone(), json!([]), keyed));
        assert_eq!(unsorted.as_deref(), Some("input data is not sorted"));
    }
    // `rolling` checks the order within one input, and stops
    let unsorted = stopped(windowed("rolling", rows, json!([]), summed("rolling")?));
    let why = "argument in operation 'rolling' is not sorted, please sort the 'expr/series/column' \
               first";
    assert_eq!(unsorted.as_deref(), Some(why));
    Ok(())
}

#[test]
fn rolling_over_two_sorted_frames_stacked_by_concat_gives_wrong_rows_without_a_word() -> Result {
    let first = json!({ "rows": { "t": [0, 1, 2], "n": [1, 10, 100] } });
    let second = json!({ "rows": { "t": [0, 1, 2], "n": [1000, 10000, 100000] } });
    let stacked = |block: &str| -> Result<Value> {
        Ok(json!([
            node("first", "table", json!([]), first.clone()),
            node("second", "table", json!([]), second.clone()),
            node(
                "both",
                "concat",
                json!(["first/frame", "second/frame"]),
                json!({})
            ),
            node("block", block, json!(["both/frame"]), summed(block)?),
        ]))
    };
    // the check of order does not cross the seam between the two inputs when streamed
    let rolled = run(stacked("rolling")?)?.1?;
    assert_eq!(
        numbers(&rolled, "n")?,
        [
            1, 11, 111110, 111110, 111110, 111110
        ]
    );
    let grouped = run(stacked("group_by_dynamic")?)?.1?;
    assert_eq!(numbers(&grouped, "n")?, [11, 111100]);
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
