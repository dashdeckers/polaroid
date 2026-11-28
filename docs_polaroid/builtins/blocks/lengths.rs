//! The lengths, the index and the aggregations of the window blocks: what is refused, and where.

use polaroid_core::Stage;
use polars::prelude::{DataType, TimeUnit, col, lit};
use serde_json::{Value, json};

use super::windows::{expr, nodes, windowed};
use crate::{Result, faults_of, numbers, stopped};

/// Returns where the check refuses `block` with `args` over an index `t` of whole numbers.
fn refused_at(
    block: &str,
    args: Value,
) -> Result<Vec<(Stage, Option<String>)>> {
    let rows = json!({ "t": [0, 1, 2], "n": [1, 1, 1] });
    let found = faults_of(nodes(block, rows, json!([]), args))?;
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
    let sum = expr(col("n").sum())?;
    let args = json!({ "index_column": { "Column": "t" }, "period": "soon", "aggs": [sum] });
    let rows = json!({ "t": [0, 1, 2], "n": [1, 1, 1] });
    let found = faults_of(nodes("rolling", rows, json!([]), args))?;
    let why = "\"soon\" is not a length; Polars writes one as 1h30m, or 10i for ten steps of an \
               index of whole numbers"
        .to_owned();
    assert_eq!(found, [(Stage::Args, Some("/period".into()), why)]);
    // Polars and Python read an empty text as no length at all: an offset of nothing is taken
    let args = json!({ "index_column": { "Column": "t" }, "every": "1i", "offset": "",
                       "aggs": [sum] });
    assert_eq!(refused_at("group_by_dynamic", args)?, []);
    Ok(())
}

#[test]
fn a_window_of_nothing_or_less_is_refused_at_its_field_and_a_negative_offset_is_taken() -> Result {
    let sum = expr(col("n").sum())?;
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
fn a_length_not_fitting_the_index_is_refused_at_the_plan_and_some_index_types_stop_the_run()
-> Result {
    let sum = expr(col("n").sum())?;
    let rows = json!({ "t": [0, 1, 2], "n": [1, 1, 1] });
    let hours = json!({ "index_column": { "Column": "t" }, "period": "2h", "aggs": [sum] });
    let why = "`period` duration must be a parsed integer (i.e. use '2i', not '2d') when working \
               with a numeric column";
    let found = faults_of(nodes("rolling", rows.clone(), json!([]), hours))?;
    assert_eq!(
        found,
        [(Stage::Plan, Some("/period".into()), why.to_owned())]
    );
    let times = json!([expr(col("t").cast(
        DataType::Datetime(TimeUnit::Milliseconds, None)
    ))?]);
    let rows_of = json!({ "index_column": { "Column": "t" }, "every": "2i", "aggs": [sum] });
    let found = faults_of(nodes(
        "group_by_dynamic",
        rows.clone(),
        times,
        rows_of.clone(),
    ))?;
    let why = "`every` duration may not be a parsed integer (i.e. use '2d', not '2i') when working \
               with a temporal column";
    assert_eq!(
        found,
        [(Stage::Plan, Some("/every".into()), why.to_owned())]
    );
    let texts = json!([expr(
        col("t").cast(DataType::String)
    )?]);
    let found = faults_of(nodes(
        "group_by_dynamic",
        rows.clone(),
        texts,
        rows_of.clone(),
    ))?;
    let why = "unsupported data type: str for temporal/index column, expected UInt64, UInt32, \
               Int64, Int32, Datetime, Date, Duration, or Time";
    assert_eq!(
        found,
        [(Stage::Plan, Some("/every".into()), why.to_owned())]
    );
    // a type the lengths fit, but `group_by_dynamic` takes no window of, stops at the run
    let unsigned = json!([expr(
        col("t").cast(DataType::UInt32)
    )?]);
    let stopped_by = stopped(windowed("group_by_dynamic", rows, unsigned, rows_of));
    let why = "expected any of the following dtypes: { Date, Datetime, Int32, Int64 }, got u32";
    assert_eq!(stopped_by.as_deref(), Some(why));
    Ok(())
}

#[test]
fn an_index_column_may_be_an_expression_and_one_polars_cannot_find_is_refused_at_it() -> Result {
    let sum = expr(col("n").sum())?;
    let rows = json!({ "t": [0, 1, 2], "n": [1, 1, 1] });
    let doubled = expr((col("t") * lit(2)).alias("u"))?;
    let args = json!({ "index_column": doubled, "period": "2i", "aggs": [sum] });
    let rolled = windowed("rolling", rows.clone(), json!([]), args)?;
    assert_eq!(rolled.get_column_names(), ["u", "n"]);
    assert_eq!(numbers(&rolled, "u")?, [0, 2, 4]);
    // without the guard, Polars unwraps the missing column and panics as it builds the plan
    let missing = expr(col("zz") + lit(1))?;
    let args = json!({ "index_column": missing, "period": "2i", "aggs": [sum] });
    let found = faults_of(nodes("rolling", rows.clone(), json!([]), args.clone()))?;
    let why = "not found: unable to find column \"zz\"; valid columns: [\"t\", \"n\"]";
    assert_eq!(
        found,
        [(Stage::Plan, Some("/index_column".into()), why.to_owned())]
    );
    assert!(stopped(windowed("rolling", rows, json!([]), args)).is_some());
    Ok(())
}

#[test]
fn an_aggregation_named_like_the_index_or_a_bound_is_refused_at_its_place_in_aggs() -> Result {
    let rows = json!({ "t": [0, 1, 2], "k": [1, 1, 1], "n": [1, 1, 1] });
    let sum = expr(col("n").sum())?;
    let last = expr(col("t").max())?;
    let rolling = json!({ "index_column": { "Column": "t" }, "period": "2i", "aggs": [sum, last] });
    let found = faults_of(nodes("rolling", rows.clone(), json!([]), rolling))?;
    let why = "the window makes a column `t` already: give this aggregation another name with an \
               alias";
    assert_eq!(
        found,
        [(Stage::Plan, Some("/aggs/1".into()), why.to_owned())]
    );
    let low = expr(
        col("n")
            .min()
            .alias("_lower_boundary"),
    )?;
    let bounded = json!({ "index_column": { "Column": "t" }, "every": "2i", "aggs": [low],
                          "include_boundaries": true });
    let found = faults_of(nodes("group_by_dynamic", rows.clone(), json!([]), bounded))?;
    assert_eq!(
        found
            .first()
            .map(|fault| fault.1.clone()),
        Some(Some("/aggs/0".into()))
    );
    // an aggregation named like a key is Polars' own fault at the check
    let key = expr(
        col("n")
            .max()
            .alias("k"),
    )?;
    let keyed = json!({ "index_column": { "Column": "t" }, "period": "2i", "aggs": [key],
                        "group_by": [{ "Column": "k" }] });
    let why = "Polars cannot tell its columns: duplicate: column with name 'k' has more than one \
               occurrence";
    let found = faults_of(nodes("rolling", rows, json!([]), keyed))?;
    assert_eq!(found, [(Stage::Columns, None, why.to_owned())]);
    Ok(())
}
