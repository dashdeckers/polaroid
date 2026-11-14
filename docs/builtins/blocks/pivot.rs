//! The block `pivot`: a column of each named value of `on`, checked and streamed as a run is.

use polaroid_builtins::Pivot;
use polaroid_core::{Refusal, Stage};
use polars::prelude::{DataFrame, DataType, Expr, col, element};
use serde_json::{Value, json};

use crate::{Result, faults, node, numbers, numbers_or_nulls, over, refused, run, sorted, stopped};

/// Returns `expr` as a file writes it.
fn expr(expr: Expr) -> Result<Value> {
    Ok(serde_json::to_value(expr)?)
}

/// Returns the days, kinds and two columns of values that the tests pivot.
fn days() -> Value {
    json!({ "day": [1, 1, 2, 2, 2], "kind": [10, 20, 10, 20, 30], "n": [1, 2, 3, 4, 5],
            "m": [6, 7, 8, 9, 10] })
}

/// Returns the args of a pivot of `kind` into `on_columns`, by `day`, of the columns `values`.
fn by_day(
    on_columns: Value,
    values: &[&str],
) -> Value {
    let values: Vec<Value> = values
        .iter()
        .map(|name| json!({ "Column": name }))
        .collect();
    json!({ "on": { "Column": "kind" }, "on_columns": on_columns,
            "index": [{ "Column": "day" }], "values": values, "maintain_order": true })
}

/// Returns the columns the check finds and the rows of a pivot of `rows` with `args`.
fn pivoted(
    rows: Value,
    args: Value,
) -> Result<(Vec<String>, DataFrame)> {
    let (columns, pivoted) = run(over(rows, "pivot", args))?;
    Ok((columns, pivoted?))
}

#[test]
fn pivot_makes_a_column_of_each_value_of_on_columns_in_their_order_and_leaves_out_the_rest()
-> Result {
    let (columns, wide) = pivoted(days(), by_day(json!([20, 10]), &["n"]))?;
    assert_eq!(columns, ["day", "20", "10"]);
    assert_eq!(wide.get_column_names(), ["day", "20", "10"]);
    assert_eq!(numbers(&wide, "20")?, [2, 4]);
    assert_eq!(numbers(&wide, "10")?, [1, 3]);
    // no value is named: the index alone, as in Python
    let (columns, wide) = pivoted(days(), by_day(json!([]), &["n"]))?;
    assert_eq!(columns, ["day"]);
    assert_eq!(numbers(&wide, "day")?, [1, 2]);
    Ok(())
}

#[test]
fn several_values_name_each_column_after_its_values_column_the_separator_and_the_value() -> Result {
    let (columns, _) = pivoted(days(), by_day(json!([20, 10]), &["n", "m"]))?;
    assert_eq!(
        columns,
        [
            "day", "n_20", "n_10", "m_20", "m_10"
        ]
    );
    let mut dotted = by_day(json!([20]), &["n", "m"]);
    dotted["separator"] = json!(".");
    let (columns, wide) = pivoted(days(), dotted)?;
    assert_eq!(columns, ["day", "n.20", "m.20"]);
    assert_eq!(numbers(&wide, "m.20")?, [7, 9]);
    // `Combine` names a column after its values column also when there is one
    let mut combined = by_day(json!([20]), &["n"]);
    combined["column_naming"] = json!("Combine");
    assert_eq!(pivoted(days(), combined)?.0, ["day", "n_20"]);
    Ok(())
}

#[test]
fn index_or_values_left_out_is_every_other_column_and_both_left_out_are_refused() -> Result {
    let mut index_only = by_day(json!([20]), &[]);
    index_only
        .as_object_mut()
        .ok_or("no args")?
        .remove("values");
    assert_eq!(pivoted(days(), index_only)?.0, ["day", "n_20", "m_20"]);
    let values_only = json!({ "on": { "Column": "kind" }, "on_columns": [20],
                              "values": [{ "Column": "n" }, { "Column": "m" }] });
    assert_eq!(pivoted(days(), values_only)?.0, ["day", "n_20", "m_20"]);
    let why = "a pivot needs `index` or `values`; the one left out is every other column";
    let neither = json!({ "on": { "Column": "kind" }, "on_columns": [20] });
    assert_eq!(refused::<Pivot>(neither)?, Some(Refusal::at("/index", why)));
    Ok(())
}

#[test]
fn without_an_aggregate_function_a_cell_of_several_values_fails_at_the_run() -> Result {
    let rows = json!({ "day": [1, 1], "kind": [10, 10], "n": [1, 2] });
    let (columns, wide) = run(over(rows, "pivot", by_day(json!([10]), &["n"])))?;
    assert_eq!(columns, ["day", "10"]);
    let why = "aggregation 'item' expected no or a single value, got 2 values";
    assert_eq!(stopped(wide).as_deref(), Some(why));
    Ok(())
}

#[test]
fn an_aggregate_function_is_an_expression_over_element_and_names_no_column() -> Result {
    let rows = json!({ "day": [1, 1], "kind": [10, 10], "n": [1, 2] });
    let mut summed = by_day(json!([10]), &["n"]);
    summed["aggregate_function"] = expr(element().sum())?;
    assert_eq!(
        numbers(&pivoted(rows.clone(), summed.clone())?.1, "10")?,
        [3]
    );
    summed["aggregate_function"] = expr(col("n").sum())?;
    let why = "Polars cannot tell its columns: explicit column references are not allowed in the \
               `aggregate_function` of `pivot`";
    assert_eq!(
        faults(rows, "pivot", summed)?,
        [(Stage::Columns, None, why.to_owned())]
    );
    Ok(())
}

#[test]
fn on_columns_are_plain_values_of_one_type_and_a_null_names_the_rows_where_on_is_null() -> Result {
    let rows = json!({ "day": [1, 2, 2], "s": ["a b", "c", null], "n": [1, 2, 3] });
    let args = |on_columns: Value| {
        json!({ "on": { "Column": "s" }, "on_columns": on_columns,
                "index": [{ "Column": "day" }], "values": [{ "Column": "n" }] })
    };
    let (columns, wide) = pivoted(rows.clone(), args(json!(["c", "a b", null])))?;
    assert_eq!(columns, ["day", "c", "a b", "null"]);
    let wide = sorted(wide, "day")?;
    assert_eq!(numbers_or_nulls(&wide, "null")?, [None, Some(3)]);
    let why = "the values are not of one type: `20` would be cast to str; write every number of \
               the nested lists as a float if one is, and every field in every object";
    let mixed = faults(rows, "pivot", args(json!([20, "c"])))?;
    assert_eq!(
        mixed,
        [(Stage::Plan, Some("/on_columns".into()), why.to_owned())]
    );
    Ok(())
}

#[test]
fn a_value_of_another_kind_than_on_fails_at_the_run_and_a_date_is_written_as_its_days() -> Result {
    let (columns, wide) = run(over(days(), "pivot", by_day(json!(["20"]), &["n"])))?;
    assert_eq!(columns, ["day", "20"]);
    let why = "cannot compare string with numeric type (i64)";
    assert_eq!(stopped(wide).as_deref(), Some(why));
    // over dates, a text is Polars' fault at the check, and a whole number counts days from 1970
    let dated = |on_columns: Value| -> Result<Value> {
        let date = json!({ "exprs": [expr(col("d").cast(DataType::Date))?] });
        let args = json!({ "on": { "Column": "d" }, "on_columns": on_columns,
                           "index": [{ "Column": "day" }], "values": [{ "Column": "n" }] });
        let rows = json!({ "day": [1, 2], "d": [19723, 19724], "n": [1, 2] });
        Ok(json!([
            node("rows", "table", json!([]), json!({ "rows": rows })),
            node("dates", "with_columns", json!(["rows/frame"]), date),
            node("block", "pivot", json!(["dates/frame"]), args),
        ]))
    };
    assert!(run(dated(json!(["2024-01-01"]))?).is_err());
    let (columns, wide) = run(dated(json!([19723]))?)?;
    assert_eq!(columns, ["day", "19723"]);
    assert_eq!(numbers(&sorted(wide?, "day")?, "day")?, [1, 2]);
    Ok(())
}

#[test]
fn maintain_order_keeps_the_rows_in_the_order_their_index_first_appears() -> Result {
    let rows =
        json!({ "day": [3, 1, 2, 1, 3], "kind": [10, 20, 10, 10, 20], "n": [1, 2, 3, 4, 5] });
    let (_, kept) = pivoted(rows, by_day(json!([10, 20]), &["n"]))?;
    assert_eq!(numbers(&kept, "day")?, [3, 1, 2]);
    assert_eq!(numbers(&kept, "10")?, [1, 4, 3]);
    Ok(())
}

#[test]
fn a_value_of_on_named_like_an_index_column_is_a_fault_of_polars_at_the_check() -> Result {
    let rows = json!({ "day": [1, 2], "s": ["day", "x"], "n": [1, 2] });
    let args = json!({ "on": { "Column": "s" }, "on_columns": ["day", "x"],
                       "index": [{ "Column": "day" }], "values": [{ "Column": "n" }] });
    let why = "Polars cannot tell its columns: duplicate: column with name 'day' has more than one \
               occurrence";
    assert_eq!(
        faults(rows, "pivot", args)?,
        [(Stage::Columns, None, why.to_owned())]
    );
    Ok(())
}

#[test]
fn on_is_one_column_and_an_expression_that_is_none_is_refused_at_on() -> Result {
    let mut doubled = by_day(json!([20]), &["n"]);
    doubled["on"] = expr(col("kind") * polars::prelude::lit(2))?;
    let found = faults(days(), "pivot", doubled)?;
    assert_eq!(
        found
            .first()
            .map(|fault| (fault.0, fault.1.clone())),
        Some((Stage::Plan, Some("/on".into())))
    );
    let mut two = by_day(json!([20]), &["n"]);
    two["on"] = json!({ "Selector": { "Matches": "^(kind|m)$" } });
    let why = "Polars cannot tell its columns: `pivot` expected `on` and `on_columns` to have the \
               same amount of columns.";
    assert_eq!(
        faults(days(), "pivot", two)?,
        [(Stage::Columns, None, why.to_owned())]
    );
    Ok(())
}
