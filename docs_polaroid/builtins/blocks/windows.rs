//! The blocks of windows: rolling, and group_by_dynamic, each checked and run as a file has them.

use polars::prelude::{DataFrame, DataType, Expr, TimeUnit, col};
use serde_json::{Value, json};

use crate::{Result, node, numbers, run};

/// Returns the nodes of `block` with `args` over a `table` of `rows`, with the columns of `exprs`.
pub(super) fn nodes(
    block: &str,
    rows: Value,
    exprs: Value,
    args: Value,
) -> Value {
    let more = json!({ "exprs": exprs });
    json!([
        node("rows", "table", json!([]), json!({ "rows": rows })),
        node("more", "with_columns", json!(["rows/frame"]), more),
        node("block", block, json!(["more/frame"]), args),
    ])
}

/// Returns the rows of `block` with `args` over `rows` with `exprs`, checked and then streamed.
pub(super) fn windowed(
    block: &str,
    rows: Value,
    exprs: Value,
    args: Value,
) -> Result<DataFrame> {
    run(nodes(block, rows, exprs, args))?.1
}

/// Returns `expr` as a file writes it.
pub(super) fn expr(expr: Expr) -> Result<Value> {
    Ok(serde_json::to_value(expr)?)
}

/// Returns the sums of `n` that `block` makes with `args` over the index `t` from 0 to 4.
fn sums(
    block: &str,
    args: Value,
) -> Result<Vec<i64>> {
    let rows = json!({ "t": [0, 1, 2, 3, 4], "n": [1, 1, 1, 1, 1] });
    numbers(&windowed(block, rows, json!([]), args)?, "n")
}

#[test]
fn rolling_sums_the_window_that_ends_at_each_row_with_its_own_value_unless_closed_says_not()
-> Result {
    let args = |closed: Value| -> Result<Value> {
        let sum = expr(col("n").sum())?;
        let mut args = json!({ "index_column": { "Column": "t" }, "period": "2i", "aggs": [sum] });
        args["closed"] = closed;
        Ok(args)
    };
    let mut python = args(json!("Right"))?;
    assert_eq!(sums("rolling", python.clone())?, [1, 2, 2, 2, 2]);
    // left out, the ends are Python's; Rust's `Left` leaves a row's own value out
    python
        .as_object_mut()
        .ok_or("no args")?
        .remove("closed");
    assert_eq!(sums("rolling", python)?, [1, 2, 2, 2, 2]);
    assert_eq!(sums("rolling", args(json!("Left"))?)?, [0, 1, 2, 2, 2]);
    Ok(())
}

#[test]
fn a_length_of_steps_counts_steps_of_the_index_not_rows() -> Result {
    let rows = json!({ "t": [0, 1, 2, 4], "n": [1, 1, 1, 1] });
    let sum = expr(col("n").sum())?;
    let args = json!({ "index_column": { "Column": "t" }, "period": "3i", "aggs": [sum] });
    // the window that ends at 4 starts after 1, and holds the rows of 2 and 4
    let rolled = windowed("rolling", rows, json!([]), args)?;
    assert_eq!(numbers(&rolled, "n")?, [1, 2, 3, 2]);
    Ok(())
}

#[test]
fn group_by_dynamic_sums_windows_that_start_every_and_last_a_period() -> Result {
    let sum = expr(col("n").sum())?;
    let args = json!({ "index_column": { "Column": "t" }, "every": "2i", "aggs": [sum] });
    assert_eq!(sums("group_by_dynamic", args.clone())?, [2, 2, 1]);
    let mut longer = args;
    longer["period"] = json!("3i");
    assert_eq!(sums("group_by_dynamic", longer)?, [3, 3, 1]);
    Ok(())
}

#[test]
fn the_keys_of_group_by_give_each_group_windows_of_its_own() -> Result {
    let rows = json!({ "t": [0, 1, 0, 1], "g": [1, 1, 2, 2], "n": [1, 1, 1, 1] });
    let sum = expr(col("n").sum())?;
    let keys = json!([{ "Column": "g" }]);
    let window = json!({ "index_column": { "Column": "t" }, "period": "2i", "group_by": keys,
                         "aggs": [sum] });
    let rolled = windowed("rolling", rows.clone(), json!([]), window)?;
    assert_eq!(rolled.get_column_names(), ["g", "t", "n"]);
    assert_eq!(numbers(&rolled, "n")?, [1, 2, 1, 2]);
    let window = json!({ "index_column": { "Column": "t" }, "every": "2i", "group_by": keys,
                         "aggs": [sum] });
    let grouped = windowed("group_by_dynamic", rows, json!([]), window)?;
    assert_eq!(numbers(&grouped, "n")?, [2, 2]);
    Ok(())
}

#[test]
fn group_by_dynamic_with_no_offset_groups_a_column_of_times_and_of_dates() -> Result {
    let rows = json!({ "t": [0, 1, 1, 2], "n": [1, 1, 1, 1] });
    let sum = expr(col("n").sum())?;
    let args = json!({ "index_column": { "Column": "t" }, "every": "1d", "aggs": [sum] });
    let days = (col("t") * polars::prelude::lit(86_400_000))
        .cast(DataType::Datetime(TimeUnit::Milliseconds, None));
    for kind in [
        DataType::Datetime(TimeUnit::Milliseconds, None),
        DataType::Date,
    ] {
        let times = json!([expr(
            days.clone()
                .cast(kind)
        )?]);
        let grouped = windowed("group_by_dynamic", rows.clone(), times, args.clone())?;
        assert_eq!(numbers(&grouped, "n")?, [1, 2, 1]);
    }
    Ok(())
}

#[test]
fn include_boundaries_adds_the_bounds_of_each_window_before_the_index_and_the_check_finds_them()
-> Result {
    let sum = expr(col("n").sum())?;
    let args = json!({ "index_column": { "Column": "t" }, "every": "2i", "aggs": [sum],
                       "group_by": [{ "Column": "k" }], "include_boundaries": true });
    let rows = json!({ "t": [0, 1, 2, 3, 4], "k": [1, 1, 1, 1, 1], "n": [1, 1, 1, 1, 1] });
    let (columns, bounded) = run(nodes("group_by_dynamic", rows, json!([]), args))?;
    let bounded = bounded?;
    let names = [
        "k",
        "_lower_boundary",
        "_upper_boundary",
        "t",
        "n",
    ];
    assert_eq!(columns, names);
    assert_eq!(bounded.get_column_names(), names);
    assert_eq!(numbers(&bounded, "_lower_boundary")?, [0, 2, 4]);
    assert_eq!(numbers(&bounded, "_upper_boundary")?, [2, 4, 6]);
    Ok(())
}

#[test]
fn label_gives_each_window_its_start_its_end_or_its_first_rows_value() -> Result {
    let rows = json!({ "t": [1, 2, 3, 4, 5], "n": [1, 1, 1, 1, 1] });
    let labelled = |label: &str| -> Result<Vec<i64>> {
        let sum = expr(col("n").sum())?;
        let args = json!({ "index_column": { "Column": "t" }, "every": "2i", "aggs": [sum],
                           "label": label });
        numbers(
            &windowed("group_by_dynamic", rows.clone(), json!([]), args)?,
            "t",
        )
    };
    assert_eq!(labelled("Left")?, [0, 2, 4]);
    assert_eq!(labelled("Right")?, [2, 4, 6]);
    assert_eq!(labelled("DataPoint")?, [1, 2, 4]);
    Ok(())
}

#[test]
fn start_by_starts_the_first_window_at_a_multiple_of_every_or_at_the_first_row() -> Result {
    let rows = json!({ "t": [1, 2, 3, 4, 5], "n": [1, 1, 1, 1, 1] });
    let started = |start_by: &str| -> Result<(Vec<i64>, Vec<i64>)> {
        let sum = expr(col("n").sum())?;
        let args = json!({ "index_column": { "Column": "t" }, "every": "2i", "aggs": [sum],
                           "start_by": start_by });
        let grouped = windowed("group_by_dynamic", rows.clone(), json!([]), args)?;
        Ok((numbers(&grouped, "t")?, numbers(&grouped, "n")?))
    };
    assert_eq!(started("WindowBound")?, (vec![0, 2, 4], vec![1, 2, 2]));
    assert_eq!(started("DataPoint")?, (vec![1, 3, 5], vec![2, 2, 1]));
    Ok(())
}

#[test]
fn with_no_aggs_a_window_block_gives_the_keys_and_the_index_alone() -> Result {
    let args = json!({ "index_column": { "Column": "t" }, "every": "2i", "aggs": [] });
    let rows = json!({ "t": [0, 1, 2, 3, 4], "n": [1, 1, 1, 1, 1] });
    let grouped = windowed("group_by_dynamic", rows, json!([]), args)?;
    assert_eq!(grouped.get_column_names(), ["t"]);
    assert_eq!(numbers(&grouped, "t")?, [0, 2, 4]);
    Ok(())
}
