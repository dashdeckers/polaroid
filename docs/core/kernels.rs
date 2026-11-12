//! The tests' own kernels, and the table of kernels a caller hands the check.

mod calls;
mod groups;
mod refused;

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
        kernel("t.scale", &factor, |inputs, kwargs| {
            let factor = kwargs["factor"]
                .as_f64()
                .ok_or_else(|| Refusal::at("/factor", "is no number"))?;
            Ok(one(inputs)? * lit(factor))
        }),
        kernel("t.sum", &none, |inputs, _| Ok(one(inputs)?.sum())),
        kernel("t.pick", &how, |inputs, kwargs| {
            match kwargs["how"].as_str() {
                Some("first") => Ok(one(inputs)?.first()),
                _ => Ok(one(inputs)?.last()),
            }
        }),
        kernel("t.picky", &factor, |_, _| {
            Err(Refusal::at("/factor", "is too big"))
        }),
        kernel("t.boom", &none, |_, _| panic!("boom")),
        kernel("t.opaque", &none, |inputs, _| {
            Ok(one(inputs)?.map(Ok, |_, field| Ok(field.clone())))
        }),
        refused("off", "the plugin `off` is found and not loaded"),
    ])
}

/// Returns the pipeline that `check` makes of `fields` with the tests' blocks and kernels.
pub(crate) fn checked(fields: Value) -> Result<Pipeline> {
    Ok(check(&document(fields)?, &registry(), &kernels()))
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
fn written(expression: Expr) -> Value {
    serde_json::to_value(expression).unwrap_or_default()
}

#[test]
fn the_table_lists_each_kernel_with_its_kwargs_made_whole_in_the_order_given() {
    let table = kernels();
    let names: Vec<&str> = table
        .list()
        .map(|(name, _)| name)
        .collect();
    assert_eq!(
        names,
        [
            "t.scale", "t.sum", "t.pick", "t.picky", "t.boom", "t.opaque", "off"
        ]
    );
    let pick = table
        .list()
        .find(|(name, _)| *name == "t.pick")
        .map(|(_, schema)| schema.cloned());
    let how = json!({ "how": { "type": "string", "enum": ["first", "last"] } });
    assert_eq!(pick, Some(Ok(kwargs(how, json!(["how"])))));
    let off = table
        .list()
        .last()
        .map(|(_, schema)| schema.err());
    assert_eq!(off, Some(Some("the plugin `off` is found and not loaded")));
}

#[test]
fn a_ref_that_leads_back_to_itself_or_names_no_def_takes_anything_and_keeps_what_stands_beside_it()
{
    let tree = json!({
        "properties": {
            "tree": { "$ref": "#/$defs/Tree" },
            "gone": { "$ref": "#/$defs/Gone", "description": "kept" },
        },
        "$defs": { "Tree": { "type": "array", "items": { "$ref": "#/$defs/Tree" } } },
    });
    let table = Kernels::new([kernel(
        "t.tree",
        &tree,
        |inputs, _| one(inputs),
    )]);
    let whole = json!({ "properties": {
        "tree": { "type": "array", "items": {} },
        "gone": { "description": "kept" },
    } });
    let listed: Vec<_> = table
        .list()
        .map(|(_, schema)| schema.cloned())
        .collect();
    assert_eq!(listed, [Ok(whole)]);
}

#[test]
fn a_name_given_twice_keeps_its_first_place_and_its_last_entry() {
    let none = kwargs(json!({}), json!([]));
    let table = Kernels::new([
        kernel("a", &none, |inputs, _| one(inputs)),
        kernel("b", &none, |inputs, _| one(inputs)),
        refused("a", "is gone"),
    ]);
    let listed: Vec<_> = table
        .list()
        .map(|(name, schema)| (name, schema.err()))
        .collect();
    assert_eq!(
        listed,
        [
            ("a", Some("is gone")),
            ("b", None)
        ]
    );
}
