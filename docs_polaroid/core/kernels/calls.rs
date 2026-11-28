//! A kernel's call where it stands: its inputs and kwargs resolved first, then the call made.

use polaroid_core::Stage;
use polars::prelude::{col, lit};
use serde_json::{Result, Value, json};

use super::{checked, keep, scale, written};
use crate::check::{args, fault_at};

/// Returns what stands left of `> 0` in the first predicate of the node `id`.
fn left(
    fields: Value,
    id: &str,
) -> Result<Value> {
    let args = args(&checked(fields)?, id).unwrap_or_default();
    Ok(args["predicates"][0]["BinaryExpr"]["left"].clone())
}

#[test]
fn a_kernel_call_in_args_becomes_the_expression_its_call_makes() -> Result<()> {
    let call = scale(json!({ "Column": "n" }), json!(2));
    let made = left(json!({ "nodes": [keep("k", call)] }), "k")?;
    assert_eq!(made, written(col("n") * lit(2.0)));
    Ok(())
}

#[test]
fn a_kernel_call_in_a_named_expression_or_a_function_is_made_where_it_is_used() -> Result<()> {
    let doubled = written(col("n") * lit(2.0));
    let expressions = json!({
        "doubled": scale(json!({ "Column": "n" }), json!(2)),
        "scaled": scale(json!({ "$arg": "x" }), json!({ "$arg": "by" })),
    });
    let file =
        |left: Value| json!({ "nodes": [keep("k", left)], "expressions": expressions.clone() });
    let named = file(json!({ "$expr": "doubled" }));
    assert_eq!(left(named, "k")?, doubled);
    let given = json!({ "x": { "Column": "n" }, "by": 2 });
    let called = file(json!({ "$expr": "scaled", "with": given }));
    assert_eq!(left(called, "k")?, doubled);
    Ok(())
}

#[test]
fn a_kwarg_may_name_a_value_or_be_an_expression_worked_out_to_the_number_it_takes() -> Result<()> {
    let file = |factor: Value| {
        json!({
            "nodes": [keep("k", scale(json!({ "Column": "n" }), factor))],
            "values": { "twice": 2 },
            "expressions": { "two": { "Literal": { "Dyn": { "Int": 2 } } } },
        })
    };
    let doubled = written(col("n") * lit(2.0));
    assert_eq!(left(file(json!({ "$value": "twice" })), "k")?, doubled);
    assert_eq!(left(file(json!({ "$expr": "two" })), "k")?, doubled);
    Ok(())
}

#[test]
fn a_kernel_call_may_take_another_as_an_input_and_the_inner_is_made_first() -> Result<()> {
    let inner = scale(json!({ "Column": "n" }), json!(2));
    let made = left(json!({ "nodes": [keep("k", scale(inner, json!(3)))] }), "k")?;
    assert_eq!(made, written(col("n") * lit(2.0) * lit(3.0)));
    Ok(())
}

#[test]
fn a_kernel_call_where_a_number_is_taken_is_worked_out_as_an_expression_is() -> Result<()> {
    let sum = json!({ "$kernel": "t.sum", "inputs": [{ "Literal": { "Dyn": { "Int": 4 } } }] });
    let rows = json!({ "id": "r", "block": "rows", "args": { "columns": { "a": [sum] } } });
    let pipeline = checked(json!({ "nodes": [rows] }))?;
    assert_eq!(
        args(&pipeline, "r"),
        Some(json!({ "columns": { "a": [4] } }))
    );
    Ok(())
}

#[test]
fn a_kernel_call_that_reads_a_column_where_a_number_is_taken_is_refused() -> Result<()> {
    let sum = json!({ "$kernel": "t.sum", "inputs": [{ "Column": "n" }] });
    let rows = json!({ "id": "r", "block": "rows", "args": { "columns": { "a": [sum] } } });
    let pipeline = checked(json!({ "nodes": [rows] }))?;
    let fault =
        fault_at(&pipeline, "r").map(|(stage, at, why)| (stage, at, why.starts_with("`t.sum`")));
    assert_eq!(
        fault,
        Some((Stage::Args, Some("/columns/a/0".to_owned()), true))
    );
    Ok(())
}
