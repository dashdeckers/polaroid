//! The holes of a group with defaults: each default checked by its hole's schema and shown in it.

use std::path::Path;

use polaroid_core::kernels::{Kernels, kernel};
use polaroid_core::{Pipeline, check};
use polars::prelude::lit;
use serde_json::{Result, Value, json};

use super::{col, few, holes};
use crate::blocks::registry;
use crate::check::read::alone;
use crate::check::read::holes::refused;
use crate::check::read::uses::use_of;
use crate::check::{args, checked, document};

/// Returns the pipeline of `fields` with one kernel, `t.k`, whose kwargs have the schemas `kwargs`.
fn with_kernel(
    fields: Value,
    kwargs: Value,
) -> Result<Pipeline> {
    let schema = json!({ "type": "object", "properties": kwargs });
    let kernels = Kernels::new([kernel(
        "t.k",
        &[],
        &schema,
        |_, _| Ok(lit(true)),
    )]);
    Ok(check(
        &document(fields)?,
        &registry(),
        &kernels,
        Some(Path::new("")),
    ))
}

/// Returns a group whose filter calls `t.k` with the hole `$h` as each of the kwargs `names`.
fn calling(
    names: &[&str],
    defaults: Value,
) -> Value {
    let kwargs: serde_json::Map<String, Value> = names
        .iter()
        .map(|name| (name.to_string(), json!({ "$arg": "h" })))
        .collect();
    let call = json!({ "$kernel": "t.k", "inputs": [], "kwargs": kwargs });
    json!({ "defaults": defaults, "nodes": [alone("k", "filter", json!({ "predicates": [call] }))] })
}

#[test]
fn the_holes_of_a_group_show_each_default_and_require_only_the_holes_without_one() -> Result<()> {
    let mut groups = json!({ "few": few() });
    groups["few"]["defaults"] = json!({ "keep": col("n"), "path": "in.csv" });
    let pipeline = checked(json!({ "nodes": [], "groups": groups }))?;
    let expr = json!({ "$ref": "#/$defs/Expr" });
    let properties = json!({
        "path": { "type": "string", "default": "in.csv" },
        "keep": { "$ref": "#/$defs/Expr", "default": col("n") },
        "ps": { "type": "array", "items": expr },
    });
    assert_eq!(
        holes(&pipeline, "few"),
        Some(json!({ "type": "object", "properties": properties, "required": ["ps"] }))
    );
    Ok(())
}

#[test]
fn a_default_of_null_is_taken_where_every_place_of_the_hole_takes_null_and_refused_where_one_does_not()
-> Result<()> {
    let kwargs = json!({
        "a": { "type": ["integer", "null"] },
        "b": { "anyOf": [{ "type": "integer" }, { "type": "null" }] },
        "c": { "type": "integer" },
    });
    let pipeline = with_kernel(
        json!({
            "nodes": [use_of("u", "both", json!({}))],
            "groups": {
                "both": calling(&["a", "b"], json!({ "h": null })),
                "one": calling(&["a", "c"], json!({ "h": null })),
            },
        }),
        kwargs,
    )?;
    let both = holes(&pipeline, "both").map(|holes| holes["properties"]["h"]["default"].clone());
    assert_eq!(both, Some(Value::Null));
    assert_eq!(args(&pipeline, "u"), Some(json!({ "h": null })));
    let why = "`defaults`: `h` is null, where a number is taken";
    assert_eq!(
        refused(&pipeline, "one"),
        Some(("/defaults/h".to_owned(), why.to_owned()))
    );
    Ok(())
}

#[test]
fn a_hole_whose_schema_is_true_shows_its_default_alone_and_one_whose_schema_is_false_takes_none()
-> Result<()> {
    let pipeline = with_kernel(
        json!({
            "nodes": [],
            "groups": {
                "any": calling(&["any"], json!({ "h": [1] })),
                "no": calling(&["no"], json!({ "h": [1] })),
            },
        }),
        json!({ "any": true, "no": false }),
    )?;
    let any =
        json!({ "type": "object", "properties": { "h": { "default": [1] } }, "required": [] });
    assert_eq!(holes(&pipeline, "any"), Some(any));
    let why = "`defaults`: `h` is a list, where nothing is taken";
    assert_eq!(
        refused(&pipeline, "no"),
        Some(("/defaults/h".to_owned(), why.to_owned()))
    );
    Ok(())
}
