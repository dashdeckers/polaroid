//! The holes of a group with defaults: each default shown as JSON Schema's own `default`.

use std::path::Path;

use polaroid_core::check;
use polaroid_core::kernels::{Kernels, kernel};
use polars::prelude::lit;
use serde_json::{Result, json};

use super::{col, few, holes};
use crate::blocks::registry;
use crate::check::read::alone;
use crate::check::{checked, document};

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
fn a_default_of_a_hole_whose_schema_is_true_is_shown_beside_it() -> Result<()> {
    let any = json!({ "type": "object", "properties": { "any": true } });
    let kernels = Kernels::new([kernel(
        "t.any",
        &any,
        |_, _| Ok(lit(true)),
    )]);
    let call = json!({ "$kernel": "t.any", "inputs": [], "kwargs": { "any": { "$arg": "a" } } });
    let file = document(json!({
        "nodes": [],
        "groups": { "g": {
            "defaults": { "a": [1] },
            "nodes": [alone("k", "filter", json!({ "predicates": [call] }))],
        } },
    }))?;
    let pipeline = check(&file, &registry(), &kernels, Path::new(""));
    let a = json!({ "allOf": [true], "default": [1] });
    assert_eq!(
        holes(&pipeline, "g"),
        Some(json!({ "type": "object", "properties": { "a": a }, "required": [] }))
    );
    Ok(())
}
