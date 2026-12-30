//! The kwargs of a call judged by the kernel's schema: an object, null where it is taken, and more.

use std::path::Path;

use polaroid_core::kernels::kernel;
use polaroid_core::{Kernels, Pipeline, Stage, check};
use serde_json::{Result, Value, json};

use super::{checked, keep, one};
use crate::blocks::registry;
use crate::check::{document, fault_at};

/// Returns the pipeline of `fields` checked with `table`.
fn with(
    table: &Kernels,
    fields: Value,
) -> Result<Pipeline> {
    Ok(check(
        &document(fields)?,
        &registry(),
        table,
        Some(Path::new("")),
    ))
}

/// Returns a call of `name` on the column `n` with `kwargs`.
fn call(
    name: &str,
    kwargs: Value,
) -> Value {
    json!({ "$kernel": name, "inputs": [{ "Column": "n" }], "kwargs": kwargs })
}

#[test]
fn kwargs_that_are_no_object_are_refused_alike_however_they_are_written() -> Result<()> {
    let at = Some("/predicates/0/BinaryExpr/left".to_owned());
    let refused = |said: &str| {
        let why = format!("`t.scale`: `kwargs` is {said}, where an object is taken");
        Some((Stage::Args, at.clone(), why))
    };
    let file = |node: Value| {
        json!({
            "nodes": [node],
            "values": { "five": 5 },
            "expressions": { "n": { "Column": "n" } },
            "groups": { "g": { "nodes": [keep("f", call("t.scale", json!({ "$arg": "kw" })))] } },
        })
    };
    let cases = [
        (json!(5), "the number 5"),
        (json!({ "$value": "five" }), "the number 5"),
        (json!([1, 2]), "a list"),
        (json!({ "$expr": "n" }), "an expression"),
        (json!({ "Column": "n" }), "an expression"),
    ];
    for (kwargs, said) in cases {
        let pipeline = checked(file(keep("k", call("t.scale", kwargs))))?;
        assert_eq!(fault_at(&pipeline, "k"), refused(said), "{said}");
    }
    let used = json!({ "id": "u", "block": "g", "with": { "kw": 5 } });
    let pipeline = checked(file(used))?;
    assert_eq!(fault_at(&pipeline, "u/f"), refused("the number 5"));
    assert!(matches!(pipeline.holes(&"g".into()), Some(Ok(_))));
    Ok(())
}

#[test]
fn null_is_taken_where_the_schema_of_a_kwarg_allows_it_and_refused_where_it_does_not() -> Result<()>
{
    let schema = json!({
        "type": "object",
        "properties": {
            "number": { "type": ["number", "null"] },
            "mode": { "anyOf": [{ "$ref": "#/$defs/Mode" }, { "type": "null" }] },
            "flag": { "type": "boolean" },
        },
        "$defs": { "Mode": { "type": "string", "enum": ["up", "down"] } },
    });
    let table = Kernels::new([kernel(
        "t.maybe",
        &["column"],
        &schema,
        |inputs, _| one(inputs),
    )]);
    let given = json!({ "number": null, "mode": null });
    let pipeline = with(
        &table,
        json!({
            "nodes": [
                keep("k", call("t.maybe", given)),
                keep("wrong", call("t.maybe", json!({ "flag": null }))),
                { "id": "u", "block": "g", "with": { "n": null } },
            ],
            "groups": { "g": { "nodes": [
                keep("f", call("t.maybe", json!({ "number": { "$arg": "n" } }))),
            ] } },
        }),
    )?;
    let faults: Vec<String> = pipeline
        .faults()
        .map(|fault| fault.why.clone())
        .collect();
    assert_eq!(
        faults,
        ["`t.maybe`: `flag` is null, where true or false is taken"]
    );
    Ok(())
}

#[test]
fn a_schema_that_lists_no_properties_takes_any_kwargs_and_its_required_ones_are_still_needed()
-> Result<()> {
    let schemas = [
        ("t.true", json!(true)),
        ("t.empty", json!({})),
        (
            "t.any",
            json!({ "anyOf": [{ "type": "object", "properties": { "a": {} } }] }),
        ),
        ("t.needs", json!({ "type": "object", "required": ["a"] })),
    ];
    let table = Kernels::new(
        schemas
            .iter()
            .map(|(name, schema)| kernel(*name, &["column"], schema, |inputs, _| one(inputs))),
    );
    let nodes: Vec<Value> = schemas
        .iter()
        .map(|(name, _)| keep(&name.replace('.', "_"), call(name, json!({ "x": 1 }))))
        .collect();
    let pipeline = with(&table, json!({ "nodes": nodes }))?;
    let faults: Vec<String> = pipeline
        .faults()
        .map(|fault| fault.why.clone())
        .collect();
    assert_eq!(faults, ["`t.needs` takes `a`, which is not given"]);
    Ok(())
}
