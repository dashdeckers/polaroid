//! A hole in a kernel's call: given by a use or a call, and typed by the kernel's schema.

use polaroid_core::names::holes;
use polaroid_core::{Fault, Stage};
use polars::prelude::{col, lit};
use serde_json::{Result, Value, json};

use super::{checked, keep, kernels, scale, written};
use crate::check::{args, document, fault_at};

/// Returns a file with the group `scaled`, whose filter calls `t.scale` on `$x` by `$by`.
fn scaled(with: Value) -> Value {
    json!({
        "nodes": [{ "id": "u", "block": "scaled", "with": with }],
        "groups": { "scaled": { "nodes": [
            keep("f", scale(json!({ "$arg": "x" }), json!({ "$arg": "by" }))),
        ] } },
        "expressions": { "two": { "Literal": { "Dyn": { "Int": 2 } } } },
    })
}

#[test]
fn an_input_and_a_kwarg_may_be_holes_of_a_group_typed_by_the_kernels_schema() -> Result<()> {
    let pipeline = checked(scaled(
        json!({ "x": { "Column": "n" }, "by": { "$expr": "two" } }),
    ))?;
    let holes = pipeline
        .holes(&"scaled".into())
        .and_then(|holes| holes.ok());
    let properties = json!({ "x": { "$ref": "#/$defs/Expr" }, "by": { "type": "number" } });
    assert_eq!(
        holes.map(|holes| holes["properties"].clone()),
        Some(properties)
    );
    let left =
        args(&pipeline, "u/f").map(|args| args["predicates"][0]["BinaryExpr"]["left"].clone());
    assert_eq!(left, Some(written(col("n") * lit(2.0))));
    Ok(())
}

#[test]
fn a_kwarg_a_use_gives_is_judged_by_the_kernels_schema_at_the_node_under_it() -> Result<()> {
    let pipeline = checked(scaled(json!({ "x": { "Column": "n" }, "by": "two" })))?;
    let why = "`t.scale`: `factor` is the text \"two\", where a number is taken";
    let at = Some("/predicates/0/BinaryExpr/left".to_owned());
    assert_eq!(
        fault_at(&pipeline, "u/f"),
        Some((Stage::Args, at, why.to_owned()))
    );
    Ok(())
}

#[test]
fn a_group_that_calls_a_refused_kernel_is_faulty_and_its_use_says_why() -> Result<()> {
    let off = json!({ "$kernel": "off.sum", "inputs": [{ "$arg": "x" }] });
    let pipeline = checked(json!({
        "nodes": [{ "id": "u", "block": "g", "with": { "x": { "Column": "n" } } }],
        "groups": { "g": { "nodes": [keep("f", off)] } },
    }))?;
    let why = "`off.sum`: the plugin `off` is found and not loaded";
    let fault = pipeline
        .holes(&"g".into())
        .and_then(|holes| holes.err());
    let at = "/nodes/0/args/predicates/0/BinaryExpr/left";
    assert_eq!(
        fault.map(|fault| (fault.at.clone(), fault.why.clone())),
        Some((Some(at.into()), why.to_owned()))
    );
    let used = Some((Stage::Args, None, format!("`g`: {why}")));
    assert_eq!(fault_at(&pipeline, "u"), used);
    Ok(())
}

#[test]
fn a_function_with_an_open_hole_in_a_kernel_call_is_checked_alone_without_the_call() -> Result<()> {
    let file = document(json!({
        "nodes": [],
        "expressions": {
            "scaled": scale(json!({ "$arg": "x" }), json!({ "$arg": "by" })),
            "wrong": scale(json!({ "$arg": "x" }), json!(2)),
        },
    }))?;
    let properties = json!({ "x": { "$ref": "#/$defs/Expr" }, "by": { "type": "number" } });
    let found = holes(&file, &kernels(), &"scaled".into()).map(|holes| holes["properties"].clone());
    assert_eq!(found, Ok(properties));
    let unknown = json!({ "$kernel": "t.nope", "inputs": [{ "$arg": "x" }] });
    let file = document(json!({ "nodes": [], "expressions": { "f": unknown } }))?;
    let refused = holes(&file, &kernels(), &"f".into()).map_err(|fault: Fault| fault.why);
    assert_eq!(refused, Err("no kernel is called 't.nope'".to_owned()));
    Ok(())
}
