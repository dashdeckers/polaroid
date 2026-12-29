//! `table`: a frame written in the file, as rows or as columns, typed by the core's one rule.

use std::path::Path;

use polaroid_builtins::Table;
use polaroid_core::{Block, Document, Kernels, check};
use polars::prelude::*;
use serde_json::{Value, json};

use super::{framed, scan_faults, scanned};
use crate::{Result, checked, node, registry};

/// Returns the rows of a `table` of `rows`, streamed as a run does.
fn table(rows: Value) -> Result<DataFrame> {
    scanned("table", json!({ "rows": rows }))
}

#[test]
fn a_table_of_rows_has_a_column_per_key_in_the_order_keys_first_appear() -> Result {
    let read = table(json!([{ "name": "a", "limit": 3 }, { "zone": "eu", "name": "b" }]))?;
    let expected = df!(
        "name" => ["a", "b"],
        "limit" => [Some(3i64), None],
        "zone" => [None, Some("eu")],
    )?;
    assert!(read.equals_missing(&expected));
    Ok(())
}

#[test]
fn a_table_of_columns_is_the_same_frame_with_its_columns_in_the_order_written() -> Result {
    let read = table(json!({ "zone": ["eu", "us"], "name": ["a", "b"] }))?;
    assert_eq!(read.get_column_names(), ["zone", "name"]);
    let rows = table(json!([{ "zone": "eu", "name": "a" }, { "zone": "us", "name": "b" }]))?;
    assert_eq!(read, rows);
    Ok(())
}

#[test]
fn a_column_with_one_float_makes_every_number_in_it_a_float() -> Result {
    let read = table(json!([{ "limit": 3 }, { "limit": 4.5 }]))?;
    assert_eq!(read, df!("limit" => [3.0, 4.5])?);
    Ok(())
}

#[test]
fn a_column_of_two_types_or_of_another_length_is_refused_at_rows() -> Result {
    let advice = "write every number of the nested lists as a float if one is, and every field \
                  in every object";
    let mixed = json!({ "rows": [{ "limit": 3 }, { "limit": "high" }] });
    let cast = "the values are not of one type: `3` would be cast to str";
    assert_eq!(
        scan_faults("table", mixed)?,
        [format!(
            "Plan scan, at /rows: `limit`: {cast}; {advice}"
        )]
    );
    // a value inside a list is not cast to fit the others either
    let nested = json!({ "rows": { "limits": [[1], [2.5]] } });
    let cast = "the values are not of one type: `[1]` would be cast to list[f64]";
    assert_eq!(
        scan_faults("table", nested)?,
        [format!(
            "Plan scan, at /rows: `limits`: {cast}; {advice}"
        )]
    );
    let uneven = json!({ "rows": { "name": ["a", "b"], "limit": [3] } });
    assert_eq!(
        scan_faults("table", uneven)?,
        [
            "Plan scan, at /rows: lengths don't match: could not create a new DataFrame: height \
             of column 'limit' (1) does not match height of column 'name' (2)"
        ]
    );
    Ok(())
}

#[test]
fn rows_of_neither_form_are_refused_at_rows_with_both_forms_shown() -> Result {
    let forms = "Args scan, at /rows: a table is a list of rows, such as \
                 `[{\"a\": 1}, {\"a\": 2}]`, or an object of columns, such as `{\"a\": [1, 2]}`";
    for rows in [
        json!(3),
        json!([1, 2]),
        json!({ "a": 1 }),
    ] {
        assert_eq!(scan_faults("table", json!({ "rows": rows }))?, [forms]);
    }
    Ok(())
}

#[test]
fn a_table_given_as_a_value_of_the_file_reads_the_named_value() -> Result {
    let file = json!({
        "polars": polars::VERSION,
        "values": { "limits": { "name": ["a", "b"], "limit": [3, 4.5] } },
        "nodes": [node("scan", "table", json!([]), json!({ "rows": { "$value": "limits" } }))],
    });
    let document: Document = serde_json::from_value(file)?;
    let pipeline = check(
        &document,
        &registry(),
        &Kernels::default(),
        Some(Path::new("")),
    );
    assert_eq!(
        framed(&pipeline, "scan")?,
        df!("name" => ["a", "b"], "limit" => [3.0, 4.5])?
    );
    Ok(())
}

#[test]
fn a_table_reads_no_file() -> Result {
    let mut block: Table = serde_json::from_value(json!({ "rows": [{ "a": 1 }] }))?;
    assert!(
        block
            .reads()
            .is_empty()
    );
    Ok(())
}

#[test]
fn an_empty_table_has_no_rows_and_a_literal_adds_one_unless_it_has_a_column() -> Result {
    for (rows, height) in [
        (json!([]), 1),
        (json!({}), 1),
        (json!({ "a": [] }), 0),
    ] {
        assert_eq!(table(rows.clone())?.height(), 0, "{rows}");
        let pipeline = checked(json!([
            node("scan", "table", json!([]), json!({ "rows": rows })),
            node(
                "two",
                "with_columns",
                json!(["scan/frame"]),
                json!({ "exprs": [{ "Alias": [{ "Literal": { "Dyn": { "Int": 2 } } }, "two"] }] })
            ),
        ]))?;
        // as in Python, a literal over a frame of no columns makes one row
        assert_eq!(framed(&pipeline, "two")?.height(), height, "{rows}");
    }
    Ok(())
}
