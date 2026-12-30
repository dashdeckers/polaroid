//! The tests' own kernels, and the table of kernels a caller hands the check.

mod calls;
mod groups;
mod kwargs;
mod refused;
mod table;

use std::path::Path;

use polaroid_core::kernels::{kernel, refused};
use polaroid_core::{Kernels, Pipeline, Refusal, check};
use polars::prelude::{Expr, lit};
use serde_json::{Result, Value, json};

use crate::blocks::registry;
use crate::check::document;

/// Returns the schema of kwargs: an object with `properties`, of which `required` are needed.
fn kwargs(
    properties: Value,
    required: Value,
) -> Value {
    json!({
        "type": "object",
        "properties": properties,
        "required": required,
        "additionalProperties": false,
    })
}

/// Returns the one input of a call, or refuses it.
fn one(inputs: &[Expr]) -> std::result::Result<Expr, Refusal> {
    match inputs {
        [input] => Ok(input.clone()),
        _ => Err(Refusal::of("takes one input")),
    }
}

/// Returns the tests' kernels, and `off`, a plugin found and not loaded.
pub(crate) fn kernels() -> Kernels {
    let factor = kwargs(json!({ "factor": { "type": "number" } }), json!(["factor"]));
    let none = kwargs(json!({}), json!([]));
    let mut how = kwargs(json!({ "how": { "$ref": "#/$defs/How" } }), json!(["how"]));
    how["$defs"] = json!({ "How": { "type": "string", "enum": ["first", "last"] } });
    Kernels::new([
        kernel("t.scale", &["column"], &factor, |inputs, kwargs| {
            let factor = kwargs["factor"]
                .as_f64()
                .ok_or_else(|| Refusal::at("/factor", "is no number"))?;
            Ok(one(inputs)? * lit(factor))
        }),
        kernel("t.sum", &["column"], &none, |inputs, _| {
            Ok(one(inputs)?.sum())
        }),
        kernel("t.pick", &["column"], &how, |inputs, kwargs| {
            match kwargs["how"].as_str() {
                Some("first") => Ok(one(inputs)?.first()),
                _ => Ok(one(inputs)?.last()),
            }
        }),
        kernel("t.picky", &[], &factor, |_, _| {
            Err(Refusal::at("/factor", "is too big"))
        }),
        kernel("t.boom", &["column"], &none, |_, _| panic!("boom")),
        kernel("t.opaque", &["column"], &none, |inputs, _| {
            Ok(one(inputs)?.map(Ok, |_, field| Ok(field.clone())))
        }),
        refused("off", "the plugin `off` is found and not loaded"),
    ])
}

/// Returns the pipeline that `check` makes of `fields` with the tests' blocks and kernels.
pub(crate) fn checked(fields: Value) -> Result<Pipeline> {
    Ok(check(
        &document(fields)?,
        &registry(),
        &kernels(),
        Some(Path::new("")),
    ))
}

/// Returns `left > 0`, a predicate around `left`.
fn positive(left: Value) -> Value {
    json!({ "BinaryExpr": {
        "left": left, "op": "Gt", "right": { "Literal": { "Dyn": { "Int": 0 } } },
    } })
}

/// Returns a filter `id` that keeps the rows where `left > 0`.
pub(crate) fn keep(
    id: &str,
    left: Value,
) -> Value {
    json!({ "id": id, "block": "filter", "args": { "predicates": [positive(left)] } })
}

/// Returns a call of `t.scale` on `input` by `factor`.
pub(crate) fn scale(
    input: Value,
    factor: Value,
) -> Value {
    json!({ "$kernel": "t.scale", "inputs": [input], "kwargs": { "factor": factor } })
}

/// Returns an expression as Polars writes it in JSON.
pub(crate) fn written(expression: Expr) -> Value {
    serde_json::to_value(expression).unwrap_or_default()
}
