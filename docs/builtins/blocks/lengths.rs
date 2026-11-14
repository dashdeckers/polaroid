//! The lengths and the index of the window blocks: what is refused, and what Polars stops on.

use polaroid_core::Stage;
use polars::prelude::{DataType, TimeUnit, col, lit};
use serde_json::{Value, json};

use super::windows::{faults, windowed, written};
use crate::{Result, numbers, stopped};

/// Returns where the check refuses `block` with `args` over an index `t` of whole numbers.
fn refused_at(
    block: &str,
    args: Value,
) -> Result<Vec<(Stage, Option<String>)>> {
    let rows = json!({ "t": [0, 1, 2], "n": [1, 1, 1] });
    let found = faults(block, rows, json!([]), args)?;
    Ok(found
        .into_iter()
        .map(|(stage, at, _)| {
            (
                stage,
                at.map(|at| {
                    at.as_str()
                        .to_owned()
                }),
            )
        })
        .collect())
}

#[test]
fn a_length_polars_cannot_read_is_refused_at_its_field_and_an_empty_one_is_no_length() -> Result {
    let sum = written(col("n").sum())?;
    let args = json!({ "index_column": { "Column": "t" }, "period": "soon", "aggs": [sum] });
    let rows = json!({ "t": [0, 1, 2], "n": [1, 1, 1] });
    let found = faults("rolling", rows, json!([]), args)?;
    let why = "`soon` is no length, such as 1h30m, or 10i for ten rows".to_owned();
    assert_eq!(found, [(Stage::Args, Some("/period".into()), why)]);
    // Polars and Python read an empty text as no length at all: an offset of nothing is taken
    let args = json!({ "index_column": { "Column": "t" }, "every": "1i", "offset": "",
                       "aggs": [sum] });
    assert_eq!(refused_at("group_by_dynamic", args)?, []);
    Ok(())
}

#[test]
fn a_window_of_nothing_or_less_is_refused_at_its_field_and_a_negative_offset_is_taken() -> Result {
    let sum = written(col("n").sum())?;
    let dynamic = |every: &str, period: Option<&str>| {
        let mut args = json!({ "index_column": { "Column": "t" }, "every": every, "aggs": [sum] });
        if let Some(period) = period {
            args["period"] = json!(period);
        }
        args
    };
    let rolling = |period: &str| {
        let index = json!({ "Column": "t" });
        json!({ "index_column": index, "period": period, "aggs": [sum] })
    };
    let cases = [
        ("group_by_dynamic", dynamic("", None), "/every"),
        ("group_by_dynamic", dynamic("0i", None), "/every"),
        ("group_by_dynamic", dynamic("-1i", None), "/every"),
        ("group_by_dynamic", dynamic("1i", Some("0i")), "/period"),
        ("group_by_dynamic", dynamic("1i", Some("-2i")), "/period"),
        ("rolling", rolling(""), "/period"),
        ("rolling", rolling("0i"), "/period"),
    ];
    for (block, args, at) in cases {
        assert_eq!(
            refused_at(block, args)?,
            [(Stage::Args, Some(at.to_owned()))]
        );
    }
    let mut moved = dynamic("1i", None);
    moved["offset"] = json!("-1i");
    assert_eq!(refused_at("group_by_dynamic", moved)?, []);
    Ok(())
}

#[test]
fn a_length_or_an_index_that_polars_refuses_only_at_the_run_is_refused_when_the_block_plans()
-> Result {
    let sum = written(col("n").sum())?;
    let rows = json!({ "t": [0, 1, 2], "n": [1, 1, 1] });
    let hours = json!({ "index_column": { "Column": "t" }, "period": "2h", "aggs": [sum] });
    let why = "`period` duration must be a parsed integer (i.e. use '2i', not '2d') when working \
               with a numeric column";
    let found = faults("rolling", rows.clone(), json!([]), hours)?;
    assert_eq!(
        found,
        [(Stage::Plan, Some("/period".into()), why.to_owned())]
    );
    let times = json!([written(col("t").cast(
        DataType::Datetime(TimeUnit::Milliseconds, None)
    ))?]);
    let rows_of = json!({ "index_column": { "Column": "t" }, "every": "2i", "aggs": [sum] });
    let found = faults("group_by_dynamic", rows.clone(), times, rows_of.clone())?;
    let why = "`every` duration may not be a parsed integer (i.e. use '2d', not '2i') when working \
               with a temporal column";
    assert_eq!(
        found,
        [(Stage::Plan, Some("/every".into()), why.to_owned())]
    );
    let texts = json!([written(
        col("t").cast(DataType::String)
    )?]);
    let found = faults("group_by_dynamic", rows, texts, rows_of)?;
    let why = "unsupported data type: str for temporal/index column, expected UInt64, UInt32, \
               Int64, Int32, Datetime, Date, Duration, or Time";
    assert_eq!(
        found,
        [(Stage::Plan, Some("/index_column".into()), why.to_owned())]
    );
    Ok(())
}

#[test]
fn an_index_column_may_be_an_expression_and_one_polars_cannot_find_is_refused_at_it() -> Result {
    let sum = written(col("n").sum())?;
    let rows = json!({ "t": [0, 1, 2], "n": [1, 1, 1] });
    let doubled = written((col("t") * lit(2)).alias("u"))?;
    let args = json!({ "index_column": doubled, "period": "2i", "aggs": [sum] });
    let rolled = windowed("rolling", rows.clone(), json!([]), args)?;
    assert_eq!(rolled.get_column_names(), ["u", "n"]);
    assert_eq!(numbers(&rolled, "u")?, [0, 2, 4]);
    // without the guard, Polars unwraps the missing column and panics as it builds the plan
    let missing = written(col("zz") + lit(1))?;
    let args = json!({ "index_column": missing, "period": "2i", "aggs": [sum] });
    let found = faults("rolling", rows.clone(), json!([]), args.clone())?;
    let why = "not found: unable to find column \"zz\"; valid columns: [\"t\", \"n\"]";
    assert_eq!(
        found,
        [(Stage::Plan, Some("/index_column".into()), why.to_owned())]
    );
    assert!(stopped(windowed("rolling", rows, json!([]), args)).is_some());
    Ok(())
}

#[test]
fn group_by_dynamic_without_keys_over_an_unsorted_index_gives_wrong_rows_without_a_word() -> Result
{
    let rows =
        json!({ "t": [3, 1, 2, 5, 4], "k": [1, 1, 2, 2, 1], "n": [1, 10, 100, 1000, 10000] });
    let sum = written(col("n").sum())?;
    let args = json!({ "index_column": { "Column": "t" }, "every": "2i", "aggs": [sum] });
    let grouped = windowed("group_by_dynamic", rows.clone(), json!([]), args.clone())?;
    // the windows from 0, 2 and 4 hold 10, 101 and 11000; the streaming engine says nothing
    assert_eq!(numbers(&grouped, "t")?, [2, 4]);
    assert_eq!(numbers(&grouped, "n")?, [111, 11000]);
    // with keys, Polars stops; `rolling` stops with keys or without
    let mut keyed = args;
    keyed["group_by"] = json!([{ "Column": "k" }]);
    let unsorted = stopped(windowed("group_by_dynamic", rows.clone(), json!([]), keyed));
    assert_eq!(unsorted.as_deref(), Some("input data is not sorted"));
    let rolling = json!({ "index_column": { "Column": "t" }, "period": "2i", "aggs": [sum] });
    let unsorted = stopped(windowed("rolling", rows, json!([]), rolling));
    let why = "argument in operation 'rolling' is not sorted, please sort the 'expr/series/column' \
               first";
    assert_eq!(unsorted.as_deref(), Some(why));
    Ok(())
}

#[test]
fn a_null_in_the_index_of_a_window_block_stops_the_run_with_polars_text() -> Result {
    let rows = json!({ "t": [0, null, 2], "n": [1, 1, 1] });
    let sum = written(col("n").sum())?;
    let rolling = json!({ "index_column": { "Column": "t" }, "period": "2i", "aggs": [sum] });
    let stopped_by = stopped(windowed("rolling", rows.clone(), json!([]), rolling));
    let why = "null values in `rolling` not supported, fill nulls.";
    assert_eq!(stopped_by.as_deref(), Some(why));
    let dynamic = json!({ "index_column": { "Column": "t" }, "every": "2i", "aggs": [sum] });
    let stopped_by = stopped(windowed("group_by_dynamic", rows, json!([]), dynamic));
    let why = "null values in `group_by_dynamic` not supported, fill nulls.";
    assert_eq!(stopped_by.as_deref(), Some(why));
    Ok(())
}
