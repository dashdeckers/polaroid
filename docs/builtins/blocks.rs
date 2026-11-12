//! The built-in blocks in one list, registered beside a program's own and checked from a file.

mod expressions;
mod joins;
mod order;
mod sinks;
mod slices;
mod stacks;
mod unique;

use polaroid_core::{FrameId, Stage};
use polars::prelude::{DataType, col};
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
        "write_csv",
        "write_parquet",
        "rows",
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
fn a_check_reads_no_rows_so_a_value_that_fails_only_at_the_run_checks() -> Result {
    let small = serde_json::to_value(col("n").strict_cast(DataType::UInt8))?;
    let pipeline = checked(json!([
        node(
            "rows",
            "rows",
            json!([]),
            json!({ "columns": { "n": [1000] } })
        ),
        node(
            "small",
            "with_columns",
            json!(["rows/frame"]),
            json!({ "exprs": [small] })
        ),
    ]))?;
    assert_eq!(
        pipeline
            .faults()
            .next(),
        None
    );
    let frame = FrameId::try_from("small/frame".to_owned())?;
    let plan = pipeline
        .plans(&[frame])
        .into_iter()
        .next()
        .ok_or("no plan")??;
    assert!(streamed(plan).is_err());
    Ok(())
}

#[test]
fn an_old_file_of_sort_unique_or_top_k_is_refused_at_the_field_that_moved() {
    let by = json!([{ "Column": "n" }]);
    let at = |block: &str, args: Value| {
        registry()
            .read(block, &args)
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
