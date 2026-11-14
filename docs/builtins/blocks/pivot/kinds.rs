//! A value of `on_columns` of another kind than `on`: a fault at the check, at the run, or a cast.

use polaroid_core::Stage;
use polars::prelude::{DataFrame, DataType, TimeUnit, col};
use serde_json::{Value, json};

use super::expr;
use crate::{Result, faults_of, node, numbers_or_nulls, run, stopped};

/// Returns the nodes of a pivot of `on`, cast to `kind` if given, into `on_columns`, by `day`.
fn pivot_of(
    on: Value,
    kind: Option<DataType>,
    on_columns: Value,
) -> Result<Value> {
    let rows = json!({ "day": [1, 2, 3], "on": on, "n": [1, 2, 3] });
    let cast = match kind {
        Some(kind) => col("on").cast(kind),
        None => col("on"),
    };
    let args = json!({ "on": { "Column": "on" }, "on_columns": on_columns,
                       "index": [{ "Column": "day" }], "values": [{ "Column": "n" }],
                       "maintain_order": true });
    Ok(json!([
        node("rows", "table", json!([]), json!({ "rows": rows })),
        node(
            "cast",
            "with_columns",
            json!(["rows/frame"]),
            json!({ "exprs": [expr(cast)?] })
        ),
        node("block", "pivot", json!(["cast/frame"]), args),
    ]))
}

/// Returns the rows of a pivot of `on`, cast to `kind` if given, into `on_columns`.
fn pivoted(
    on: Value,
    kind: Option<DataType>,
    on_columns: Value,
) -> Result<DataFrame> {
    run(pivot_of(on, kind, on_columns)?)?.1
}

/// Returns the first line of the error of the run of a pivot of `on` into `on_columns`.
fn stops(
    on: Value,
    kind: Option<DataType>,
    on_columns: Value,
) -> Result<Option<String>> {
    Ok(stopped(run(pivot_of(on, kind, on_columns)?)?.1))
}

#[test]
fn a_text_over_numbers_a_number_over_texts_or_a_flag_over_dates_fails_at_the_run() -> Result {
    let why = "cannot compare string with numeric type (i64)";
    assert_eq!(
        stops(json!([10, 20, 10]), None, json!(["20"]))?.as_deref(),
        Some(why)
    );
    assert_eq!(
        stops(json!(["a", "b", "a"]), None, json!([1]))?.as_deref(),
        Some(why)
    );
    let dates = stops(json!([1, 2, 3]), Some(DataType::Date), json!([true]))?;
    let why = "could not evaluate comparison between series 'on' of dtype: Date and series \
               'literal' of dtype: Boolean";
    assert_eq!(dates.as_deref(), Some(why));
    Ok(())
}

#[test]
fn a_text_over_dates_or_datetimes_is_a_fault_of_polars_at_the_check() -> Result {
    let why =
        "Polars cannot tell its columns: cannot compare 'date/datetime/time' to a string value";
    let microseconds = DataType::Datetime(TimeUnit::Microseconds, None);
    for kind in [DataType::Date, microseconds] {
        let found = faults_of(pivot_of(
            json!([1, 2, 3]),
            Some(kind),
            json!(["2024-01-01"]),
        )?)?;
        assert_eq!(found, [(Stage::Columns, None, why.to_owned())]);
    }
    Ok(())
}

#[test]
fn a_whole_number_over_dates_counts_days_and_over_datetimes_the_columns_own_unit() -> Result {
    // 19723 days from 1970 is 2024-01-01, and so is 1704067200000000 microseconds
    let dates = pivoted(
        json!([19723, 19724, 19723]),
        Some(DataType::Date),
        json!([19723]),
    )?;
    assert_eq!(dates.get_column_names(), ["day", "19723"]);
    assert_eq!(numbers_or_nulls(&dates, "19723")?, [Some(1), None, Some(3)]);
    let microseconds = DataType::Datetime(TimeUnit::Microseconds, None);
    let on = json!([
        19723,
        1_704_067_200_000_000_i64,
        19723
    ]);
    let datetimes = pivoted(on, Some(microseconds), json!([19723]))?;
    assert_eq!(
        numbers_or_nulls(&datetimes, "19723")?,
        [Some(1), None, Some(3)]
    );
    Ok(())
}

#[test]
fn a_flag_over_numbers_is_one_or_zero_and_a_number_or_a_text_over_flags_reads_the_flag() -> Result {
    let numbers = pivoted(json!([1, 0, 5]), None, json!([true, false]))?;
    assert_eq!(numbers_or_nulls(&numbers, "true")?, [Some(1), None, None]);
    assert_eq!(numbers_or_nulls(&numbers, "false")?, [None, Some(2), None]);
    let flags = json!([true, false, true]);
    let ones = pivoted(flags.clone(), None, json!([1]))?;
    assert_eq!(numbers_or_nulls(&ones, "1")?, [Some(1), None, Some(3)]);
    // a text is compared with the flag written as text, so "1" matches nothing
    let texts = pivoted(flags, None, json!(["true", "1"]))?;
    assert_eq!(numbers_or_nulls(&texts, "true")?, [Some(1), None, Some(3)]);
    assert_eq!(numbers_or_nulls(&texts, "1")?, [None, None, None]);
    // a flag over texts matches nothing
    let words = pivoted(json!(["a", "b", "a"]), None, json!([true]))?;
    assert_eq!(numbers_or_nulls(&words, "true")?, [None, None, None]);
    Ok(())
}

#[test]
fn a_float_over_a_32_bit_float_column_matches_only_where_both_widths_are_equal() -> Result {
    let on = json!([0.1, 0.5, 0.1]);
    let wide = pivoted(on, Some(DataType::Float32), json!([0.1, 0.5]))?;
    assert_eq!(numbers_or_nulls(&wide, "0.1")?, [None, None, None]);
    assert_eq!(numbers_or_nulls(&wide, "0.5")?, [None, Some(2), None]);
    Ok(())
}
