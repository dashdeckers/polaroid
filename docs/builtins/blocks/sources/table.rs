//! `table`: a frame written in the file, as rows or as columns, typed by the core's one rule.

use polaroid_builtins::Table;
use polaroid_core::{Block, Document, FrameId, Kernels, Pipeline, check};
use polars::prelude::*;
use serde_json::{Value, json};

use super::{faults, scanned};
use crate::{Result, checked, node, registry, streamed};

/// Returns the rows of a `table` of `rows`, streamed as a run does.
fn table(rows: Value) -> Result<DataFrame> {
    scanned("table", json!({ "rows": rows }))
}

/// Returns the frame of the node `id` of `pipeline`, streamed as a run does.
fn streamed_frame(
    pipeline: &Pipeline,
    id: &str,
) -> Result<DataFrame> {
    let plan = pipeline
        .plans(&[FrameId::new(
            id.into(),
            "frame",
        )])
        .into_iter()
        .next()
        .ok_or("no plan")??;
    streamed(plan)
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
fn a_column_of_two_kinds_or_of_another_length_is_refused_at_rows_in_polars_words() -> Result {
    let mixed = json!({ "rows": [{ "limit": 3 }, { "limit": "high" }] });
    assert_eq!(
        faults("table", mixed)?,
        [
            "Plan scan, at /rows: `limit`: unexpected value while building Series of type Int64; \
             found value of type String: \"high\""
        ]
    );
    let uneven = json!({ "rows": { "name": ["a", "b"], "limit": [3] } });
    assert_eq!(
        faults("table", uneven)?,
        [
            "Plan scan, at /rows: lengths don't match: could not create a new DataFrame: height \
             of column 'limit' (1) does not match height of column 'name' (2)"
        ]
    );
    Ok(())
}

#[test]
fn rows_of_neither_form_are_refused_at_rows_with_both_forms_shown() -> Result {
    let forms = "Args scan, at /rows: a table is a list of rows, such as `[{\"a\": 1}, {\"a\": 2}]`, \
                 or an object of columns, such as `{\"a\": [1, 2]}`";
    for rows in [
        json!(3),
        json!([1, 2]),
        json!({ "a": 1 }),
    ] {
        assert_eq!(faults("table", json!({ "rows": rows }))?, [forms]);
    }
    Ok(())
}

#[test]
fn a_table_given_as_a_value_of_the_file_reads_the_named_value() -> Result {
    let file = json!({
        "polars": polars::VERSION,
        "values": { "limits": { "name": ["a", "b"], "limit": [3, 4.5] } },
        "nodes": [node("scan", "table", json!([]), json!({ "rows": { "$value": "limits" } }))],
        "outputs": [],
    });
    let document: Document = serde_json::from_value(file)?;
    let pipeline = check(&document, &registry(), &Kernels::default());
    assert_eq!(
        streamed_frame(&pipeline, "scan")?,
        df!("name" => ["a", "b"], "limit" => [3.0, 4.5])?
    );
    Ok(())
}

#[test]
fn a_table_reads_no_file() -> Result {
    let block: Table = serde_json::from_value(json!({ "rows": [{ "a": 1 }] }))?;
    assert!(
        block
            .reads()
            .is_empty()
    );
    Ok(())
}

#[test]
fn an_empty_table_is_a_frame_of_no_columns_and_no_rows_as_polars_makes_one() -> Result {
    for rows in [json!([]), json!({})] {
        assert_eq!(table(rows.clone())?, DataFrame::empty());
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
        assert_eq!(streamed_frame(&pipeline, "two")?.height(), 1);
    }
    Ok(())
}
