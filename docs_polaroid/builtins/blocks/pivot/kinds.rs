//! A value of `on_columns` is of `on`'s kind, or a whole number over a date; else it is refused.

use polaroid_core::{Pointer, Stage};
use polars::prelude::{Categories, DataFrame, DataType, FrozenCategories, TimeUnit, TimeZone, col};
use serde_json::{Value, json};

use super::expr;
use crate::{Result, faults_of, node, numbers_or_nulls, run};

/// The end of each refusal of a value of another kind.
const KIND: &str = "a value must be of `on`'s kind, or a whole number over a date or a time";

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

/// Returns the place and the text of each refusal of a pivot of `on` into `on_columns`.
fn refusals(
    on: Value,
    kind: Option<DataType>,
    on_columns: Value,
) -> Result<Vec<(Option<Pointer>, String)>> {
    refusals_of(pivot_of(on, kind, on_columns)?)
}

/// Returns the place and the text of each refusal among the faults of `nodes`.
fn refusals_of(nodes: Value) -> Result<Vec<(Option<Pointer>, String)>> {
    let found = faults_of(nodes)?;
    Ok(found
        .into_iter()
        .filter(|fault| fault.0 == Stage::Plan)
        .map(|fault| (fault.1, fault.2))
        .collect())
}

/// Returns the one refusal of a value of another kind at `place`.
fn refusal(
    place: usize,
    why: &str,
) -> Vec<(Option<Pointer>, String)> {
    vec![(
        Some(
            format!("/on_columns/{place}")
                .as_str()
                .into(),
        ),
        format!("{why}: {KIND}"),
    )]
}

/// Returns the type of a column of dates and that of a column of datetimes in µs.
fn times() -> [DataType; 2] {
    [
        DataType::Date,
        DataType::Datetime(TimeUnit::Microseconds, None),
    ]
}

#[test]
fn a_flag_over_numbers_is_refused_at_its_place_in_on_columns() -> Result {
    let found = refusals(json!([1, 0, 5]), None, json!([null, true]))?;
    let why = "`true` is a flag and `on` is a number column";
    assert_eq!(found, refusal(1, why));
    Ok(())
}

#[test]
fn a_flag_over_texts_is_refused() -> Result {
    let found = refusals(json!(["a", "b", "a"]), None, json!([true]))?;
    assert_eq!(
        found,
        refusal(0, "`true` is a flag and `on` is a text column")
    );
    Ok(())
}

#[test]
fn a_flag_over_dates_is_refused() -> Result {
    let found = refusals(json!([1, 2, 3]), Some(DataType::Date), json!([true]))?;
    assert_eq!(
        found,
        refusal(0, "`true` is a flag and `on` is a date column")
    );
    Ok(())
}

#[test]
fn a_number_over_flags_is_refused() -> Result {
    let found = refusals(json!([true, false, true]), None, json!([1]))?;
    assert_eq!(
        found,
        refusal(0, "`1` is a number and `on` is a flag column")
    );
    Ok(())
}

#[test]
fn a_number_over_texts_is_refused() -> Result {
    let found = refusals(json!(["a", "b", "a"]), None, json!([1]))?;
    assert_eq!(
        found,
        refusal(0, "`1` is a number and `on` is a text column")
    );
    Ok(())
}

#[test]
fn a_float_over_dates_or_datetimes_is_refused() -> Result {
    let [dates, datetimes] = times();
    let found = refusals(json!([1, 2, 3]), Some(dates), json!([1.5]))?;
    assert_eq!(
        found,
        refusal(0, "`1.5` is a number and `on` is a date column")
    );
    let found = refusals(json!([1, 2, 3]), Some(datetimes), json!([1.5]))?;
    let why = "`1.5` is a number and `on` is a datetime[μs] column";
    assert_eq!(found, refusal(0, why));
    Ok(())
}

#[test]
fn a_text_over_flags_is_refused() -> Result {
    let found = refusals(json!([true, false, true]), None, json!(["true"]))?;
    let why = "`\"true\"` is a text and `on` is a flag column";
    assert_eq!(found, refusal(0, why));
    Ok(())
}

#[test]
fn a_text_over_numbers_is_refused() -> Result {
    let found = refusals(json!([10, 20, 10]), None, json!(["20"]))?;
    let why = "`\"20\"` is a text and `on` is a number column";
    assert_eq!(found, refusal(0, why));
    Ok(())
}

#[test]
fn a_text_over_dates_or_datetimes_is_refused() -> Result {
    let [dates, datetimes] = times();
    let found = refusals(json!([1, 2, 3]), Some(dates), json!(["2024-01-01"]))?;
    let why = "`\"2024-01-01\"` is a text and `on` is a date column";
    assert_eq!(found, refusal(0, why));
    let found = refusals(json!([1, 2, 3]), Some(datetimes), json!(["2024-01-01"]))?;
    let why = "`\"2024-01-01\"` is a text and `on` is a datetime[μs] column";
    assert_eq!(found, refusal(0, why));
    Ok(())
}

#[test]
fn a_flag_over_flags_takes_the_rows_of_that_flag() -> Result {
    let flags = pivoted(json!([true, false, true]), None, json!([true, false]))?;
    assert_eq!(flags.get_column_names(), ["day", "true", "false"]);
    assert_eq!(numbers_or_nulls(&flags, "true")?, [Some(1), None, Some(3)]);
    Ok(())
}

#[test]
fn a_whole_number_over_dates_counts_days_and_over_datetimes_the_columns_own_unit_in_utc() -> Result
{
    let [dates, datetimes] = times();
    let days = pivoted(json!([19723, 19724, 19723]), Some(dates), json!([19723]))?;
    assert_eq!(days.get_column_names(), ["day", "19723"]);
    assert_eq!(numbers_or_nulls(&days, "19723")?, [Some(1), None, Some(3)]);
    let on = json!([
        19723,
        1_704_067_200_000_000_i64,
        19723
    ]);
    let microseconds = pivoted(on, Some(datetimes), json!([1_704_067_200_000_000_i64]))?;
    assert_eq!(
        numbers_or_nulls(&microseconds, "1704067200000000")?,
        [None, Some(2), None]
    );
    let zone = TimeZone::opt_try_new(Some("Europe/Amsterdam"))?;
    let amsterdam = DataType::Datetime(TimeUnit::Microseconds, zone);
    let midnights = json!([
        1_704_067_200_000_000_i64,
        1_704_063_600_000_000_i64,
        0
    ]);
    let utc = pivoted(
        midnights,
        Some(amsterdam),
        json!([1_704_067_200_000_000_i64]),
    )?;
    assert_eq!(
        numbers_or_nulls(&utc, "1704067200000000")?,
        [Some(1), None, None]
    );
    Ok(())
}

#[test]
fn a_float_over_a_32_bit_float_column_is_read_in_that_width() -> Result {
    let on = json!([0.1, 0.5, 0.1]);
    let narrow = pivoted(on, Some(DataType::Float32), json!([0.1, 0.5]))?;
    assert_eq!(narrow.get_column_names(), ["day", "0.1", "0.5"]);
    assert_eq!(numbers_or_nulls(&narrow, "0.1")?, [Some(1), None, Some(3)]);
    assert_eq!(numbers_or_nulls(&narrow, "0.5")?, [None, Some(2), None]);
    Ok(())
}

#[test]
fn a_whole_number_over_whole_numbers_is_compared_exactly_also_past_2_to_the_53_over_u64() -> Result
{
    let on = json!([
        9_007_199_254_740_992_u64,
        9_007_199_254_740_993_u64,
        5
    ]);
    let ids = json!([9_007_199_254_740_993_u64]);
    let exact = pivoted(on, Some(DataType::UInt64), ids)?;
    assert_eq!(
        numbers_or_nulls(&exact, "9007199254740993")?,
        [None, Some(2), None]
    );
    Ok(())
}

#[test]
fn a_selector_in_on_is_checked_by_its_first_column_and_two_columns_stay_polars_fault() -> Result {
    let mut numbers = pivot_of(json!([1, 0, 5]), None, json!([true]))?;
    numbers[2]["args"]["on"] = json!({ "Selector": { "Matches": "^on$" } });
    let why = "`true` is a flag and `on` is a number column";
    assert_eq!(refusals_of(numbers)?, refusal(0, why));
    let mut two = pivot_of(json!(["a", "b", "a"]), None, json!([1]))?;
    two[2]["args"]["on"] = json!({ "Selector": { "Matches": "^(on|n)$" } });
    let why = "`1` is a number and `on` is a text column";
    assert_eq!(refusals_of(two.clone())?, refusal(0, why));
    two[2]["args"]["on_columns"] = json!(["a"]);
    let why = "Polars cannot tell its columns: `pivot` expected `on` and `on_columns` to have the \
               same amount of columns.";
    assert_eq!(faults_of(two)?, [(Stage::Columns, None, why.to_owned())]);
    Ok(())
}

#[test]
fn a_float_among_whole_numbers_over_dates_is_refused_at_its_own_place() -> Result {
    let found = refusals(
        json!([1, 2, 3]),
        Some(DataType::Date),
        json!([19723, 19724.5]),
    )?;
    let why = "`19724.5` is a number and `on` is a date column";
    assert_eq!(found, refusal(1, why));
    Ok(())
}

#[test]
fn a_text_over_categoricals_or_enums_and_a_whole_number_over_durations_or_times_find_their_rows()
-> Result {
    let categorical = DataType::from_categories(Categories::global());
    let letters = DataType::from_frozen_categories(FrozenCategories::new(["a", "b"])?);
    for kind in [categorical, letters] {
        let texts = pivoted(json!(["a", "b", "a"]), Some(kind), json!(["a"]))?;
        assert_eq!(numbers_or_nulls(&texts, "a")?, [Some(1), None, Some(3)]);
    }
    for kind in [
        DataType::Duration(TimeUnit::Milliseconds),
        DataType::Time,
    ] {
        let counts = pivoted(json!([1000, 2000, 1000]), Some(kind), json!([1000]))?;
        assert_eq!(numbers_or_nulls(&counts, "1000")?, [Some(1), None, Some(3)]);
    }
    Ok(())
}
