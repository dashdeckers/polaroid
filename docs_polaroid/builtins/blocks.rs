//! The built-in blocks in one list, registered beside a program's own and checked from a file.

mod columns;
mod expressions;
mod files;
mod joins;
mod lengths;
mod note;
mod order;
mod pivot;
mod shapes;
mod sinks;
mod slices;
mod sources;
mod stacks;
mod unchecked;
mod unique;
mod windows;

use std::path::Path;

use polaroid_core::{FrameId, Stage};
use serde_json::{Value, json};

use super::{Result, checked, node, numbers, registry, streamed};

#[test]
fn blocks_returns_every_built_in_block_for_a_registry_beside_a_programs_own() {
    let names: Vec<&str> = registry()
        .names()
        .collect();
    let all = [
        "input",
        "output",
        "scan_parquet",
        "scan_csv",
        "read_excel",
        "table",
        "with_columns",
        "select",
        "filter",
        "group_by",
        "join",
        "concat",
        "concat_horizontal",
        "sort",
        "top_k",
        "bottom_k",
        "unique",
        "limit",
        "tail",
        "slice",
        "rename",
        "drop",
        "drop_nulls",
        "with_row_index",
        "unnest",
        "explode",
        "unpivot",
        "rolling",
        "group_by_dynamic",
        "pivot",
        "note",
        "write_csv",
        "write_parquet",
        "write_files",
        "rows",
        "scan",
        "tally",
    ];
    assert_eq!(names, all);
}

#[test]
fn a_file_of_the_four_expression_blocks_checks_and_plans() -> Result {
    let rows = json!({ "columns": { "k": [1, 1, 2], "n": [1, 2, 3] } });
    let n = json!({ "Column": "n" });
    let two = json!({ "Literal": { "Dyn": { "Int": 2 } } });
    let product = json!({ "BinaryExpr": { "left": n, "op": "Multiply", "right": two } });
    let twice = json!({ "exprs": [{ "Alias": [product, "twice"] }] });
    let doubled = json!({ "Column": "twice" });
    let above = json!({ "BinaryExpr": { "left": doubled, "op": "Gt", "right": two } });
    let keep = json!({ "predicates": [above] });
    let sum = json!({
        "by": [{ "Column": "k" }],
        "aggs": [{ "Agg": { "Sum": n } }],
        "maintain_order": true,
    });
    let n = json!({ "exprs": [n] });
    let pipeline = checked(json!([
        node("rows", "rows", json!([]), rows),
        node("twice", "with_columns", json!(["rows/frame"]), twice),
        node("keep", "filter", json!(["twice/frame"]), keep),
        node("sum", "group_by", json!(["keep/frame"]), sum),
        node("n", "select", json!(["sum/frame"]), n),
    ]))?;
    assert_eq!(
        pipeline
            .faults()
            .next(),
        None
    );
    let frame = FrameId::try_from("n/frame".to_owned())?;
    let columns = pipeline.columns(&frame)?;
    assert_eq!(
        columns
            .iter_names()
            .collect::<Vec<_>>(),
        ["n"]
    );
    let plan = pipeline
        .plans(&[frame])
        .into_iter()
        .next()
        .ok_or("no plan")??;
    assert_eq!(numbers(&streamed(plan)?, "n")?, [2, 3]);
    Ok(())
}

#[test]
fn a_block_whose_lists_may_all_be_empty_checks_before_any_is_filled() -> Result {
    let rows = node(
        "rows",
        "rows",
        json!([]),
        json!({ "columns": { "n": [1, 2] } }),
    );
    let blocks = [
        "with_columns",
        "select",
        "filter",
        "group_by",
        "sort",
        "rename",
        "drop",
    ];
    for block in blocks {
        let added = node("added", block, json!(["rows/frame"]), json!({}));
        let pipeline = checked(json!([rows, added]))?;
        assert_eq!(
            pipeline
                .faults()
                .next(),
            None,
            "{block}"
        );
    }
    Ok(())
}

#[test]
fn a_column_that_is_not_there_is_a_fault_of_the_node_at_stage_columns() -> Result {
    let keep = json!({ "predicates": [{ "Column": "nope" }] });
    let pipeline = checked(json!([
        node(
            "rows",
            "rows",
            json!([]),
            json!({ "columns": { "n": [1, 2] } })
        ),
        node("keep", "filter", json!(["rows/frame"]), keep),
    ]))?;
    let faults: Vec<_> = pipeline
        .faults()
        .map(|fault| (fault.node.clone(), fault.stage))
        .collect();
    assert_eq!(faults, [(Some("keep".into()), Stage::Columns)]);
    Ok(())
}

#[test]
fn sort_unique_and_top_k_refuse_a_field_written_outside_options_at_that_field() {
    let by = json!([{ "Column": "n" }]);
    let at = |block: &str, args: Value| {
        registry()
            .read(block, &args, Path::new(""))
            .err()
            .and_then(|fault| fault.at)
    };
    let sort = json!({ "by": by, "descending": true });
    assert_eq!(at("sort", sort), Some("/descending".into()));
    let unique = json!({ "subset": ["n"] });
    assert_eq!(at("unique", unique), Some("/subset".into()));
    let top_k = json!({ "k": 1, "by": by, "reverse": true });
    assert_eq!(at("top_k", top_k), Some("/reverse".into()));
}

#[test]
fn the_column_blocks_refuse_a_column_written_as_text_at_its_place_and_rename_takes_text() {
    let at = |block: &str, args: Value| {
        registry()
            .read(block, &args, Path::new(""))
            .err()
            .and_then(|fault| fault.at)
    };
    let drop = json!({ "columns": ["a"] });
    assert_eq!(at("drop", drop), Some("/columns/0".into()));
    let unpivot = json!({ "on": [{ "Column": "a" }], "index": ["id"] });
    assert_eq!(at("unpivot", unpivot), Some("/index/0".into()));
    // a rename names its columns by text, so this file reads
    let rename = json!({ "mapping": { "a": "b" } });
    assert_eq!(at("rename", rename), None);
}

#[test]
fn a_window_block_refuses_an_index_column_written_as_text() {
    let sum = json!({ "Agg": { "Sum": { "Column": "n" } } });
    let text = json!({ "index_column": "t", "period": "2i", "aggs": [sum] });
    let at = registry()
        .read("rolling", &text, Path::new(""))
        .err()
        .and_then(|fault| fault.at);
    assert_eq!(at, Some("/index_column".into()));
}

#[test]
fn pivot_refuses_on_written_as_text_and_an_aggregate_function_given_by_name() {
    let at = |args: Value| {
        registry()
            .read("pivot", &args, Path::new(""))
            .err()
            .and_then(|fault| fault.at)
    };
    let text = json!({ "on": "kind", "on_columns": ["20"], "index": ["day"], "values": ["n"] });
    assert_eq!(at(text), Some("/on".into()));
    let named = json!({ "on": { "Column": "kind" }, "on_columns": [20],
                        "values": [{ "Column": "n" }], "aggregate_function": "sum" });
    assert_eq!(at(named), Some("/aggregate_function".into()));
}
