//! A hole in a kernel's call: given by a use or a call, and typed by the kernel's schema.

use polaroid_core::names::{Names, holes};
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
    let boom = |input: Value| json!({ "$kernel": "t.boom", "inputs": [input] });
    let file = document(json!({
        "nodes": [],
        "expressions": {
            "scaled": scale(json!({ "$arg": "x" }), json!({ "$arg": "by" })),
            "open": boom(json!({ "$arg": "x" })),
            "closed": boom(json!({ "Column": "n" })),
            "unknown": { "$kernel": "t.nope", "inputs": [{ "$arg": "x" }] },
        },
    }))?;
    let table = kernels();
    let names = Names {
        document: &file,
        kernels: &table,
    };
    let asked = |name: &str| holes(names, &name.into()).map_err(|fault: Fault| fault.why);
    let properties = json!({ "x": { "$ref": "#/$defs/Expr" }, "by": { "type": "number" } });
    assert_eq!(
        asked("scaled").map(|holes| holes["properties"].clone()),
        Ok(properties)
    );
    let expression = json!({ "x": { "$ref": "#/$defs/Expr" } });
    assert_eq!(
        asked("open").map(|holes| holes["properties"].clone()),
        Ok(expression)
    );
    assert_eq!(asked("closed"), Err("`t.boom` panicked: boom".to_owned()));
    assert_eq!(
        asked("unknown"),
        Err("the plugin `t` has no function `nope`".to_owned())
    );
    Ok(())
}

#[test]
fn a_use_may_give_a_kernel_call_to_a_hole_of_its_group() -> Result<()> {
    let sum = json!({ "$kernel": "t.sum", "inputs": [{ "Column": "n" }] });
    let pipeline = checked(scaled(json!({ "x": sum, "by": 2 })))?;
    let left =
        args(&pipeline, "u/f").map(|args| args["predicates"][0]["BinaryExpr"]["left"].clone());
    assert_eq!(left, Some(written(col("n").sum() * lit(2.0))));
    Ok(())
}
