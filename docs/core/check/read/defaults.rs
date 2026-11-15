//! Defaults: the value a hole of a group has when a use leaves it out.

mod holes;
mod nested;
mod refused;

use polaroid_core::{Pipeline, Stage};
use polars::prelude::{NULL, lit};
use serde_json::{Result, Value, json};

use super::holes::refused;
use super::uses::use_of;
use super::{alone, at};
use crate::check::{args, checked, fault, fault_at};

/// Returns Polars' JSON of the column `name`.
fn col(name: &str) -> Value {
    json!({ "Column": name })
}

/// Returns the group `few`: a scan of `$path`, a filter by `$keep`, a filter by the list `$ps`.
fn few() -> Value {
    json!({
        "defaults": { "path": "in.csv", "keep": col("n"), "ps": [col("m")] },
        "nodes": [
            alone("s", "scan", json!({ "path": { "$arg": "path" } })),
            alone("k", "filter", json!({ "predicates": [{ "$arg": "keep" }] })),
            alone("a", "filter", json!({ "predicates": { "$arg": "ps" } })),
        ],
    })
}

/// Returns a group whose filter keeps the literal `$x`, with `defaults`.
fn lifted(defaults: Value) -> Value {
    let args = json!({ "predicates": [{ "Literal": { "$arg": "x" } }] });
    json!({ "defaults": defaults, "nodes": [alone("k", "filter", args)] })
}

/// Returns the holes of the group `name` as the schema of an object, if they are not refused.
fn holes(
    pipeline: &Pipeline,
    name: &str,
) -> Option<Value> {
    pipeline
        .holes(&name.into())?
        .ok()
        .cloned()
}

#[test]
fn a_use_may_leave_out_a_hole_with_a_default_and_the_default_fills_it() -> Result<()> {
    let every = json!({ "path": "in.csv", "keep": col("n"), "ps": [col("m")] });
    let pipeline = checked(json!({
        "nodes": [
            use_of("given", "few", json!({ "path": "g.csv", "keep": col("g"), "ps": [] })),
            use_of("left", "few", json!({})),
            use_of("written", "few", every),
        ],
        "groups": { "few": few() },
    }))?;
    // the same group used twice: once with the hole given, once with it left out
    assert_eq!(args(&pipeline, "given/s"), Some(json!({ "path": "g.csv" })));
    assert_eq!(args(&pipeline, "left/s"), Some(json!({ "path": "in.csv" })));
    // a default where an expression is taken, and where a list of expressions is
    assert_eq!(
        args(&pipeline, "left/k"),
        Some(json!({ "predicates": [col("n")] }))
    );
    assert_eq!(
        args(&pipeline, "left/a"),
        Some(json!({ "predicates": [col("m")] }))
    );
    // a hole left out is as if the use had written its default
    for id in ["s", "k", "a"] {
        let left = args(&pipeline, &format!("left/{id}"));
        assert_eq!(left, args(&pipeline, &format!("written/{id}")), "{id}");
    }
    for id in ["given", "left", "written"] {
        assert_eq!(fault_at(&pipeline, id), None, "{id}");
    }
    Ok(())
}

#[test]
fn a_hole_without_a_default_must_still_be_given() -> Result<()> {
    let mut groups = json!({ "few": few() });
    groups["few"]["defaults"] = json!({ "keep": col("n"), "ps": [] });
    let pipeline = checked(json!({ "nodes": [use_of("u", "few", json!({}))], "groups": groups }))?;
    let why = "`few` takes `path`, which is not given";
    assert_eq!(fault(&pipeline, "u"), Some((Stage::Args, why.to_owned())));
    Ok(())
}

#[test]
fn a_use_that_gives_null_gives_null_and_not_the_default() -> Result<()> {
    let pipeline = checked(json!({
        "nodes": [
            use_of("null", "lifted", json!({ "x": null })),
            use_of("plain", "few", json!({ "path": null })),
        ],
        "groups": { "lifted": lifted(json!({ "x": 5 })), "few": few() },
    }))?;
    let literal = serde_json::to_value(lit(NULL))?;
    assert_eq!(
        args(&pipeline, "null/k"),
        Some(json!({ "predicates": [literal] }))
    );
    let why = "invalid type: null, expected path string";
    assert_eq!(fault_at(&pipeline, "plain/s"), at(Some("/path"), why));
    Ok(())
}

#[test]
fn a_default_of_null_is_taken_where_the_hole_takes_null_and_refused_where_it_does_not() -> Result<()>
{
    let mut groups = json!({ "lifted": lifted(json!({ "x": null })), "few": few() });
    groups["few"]["defaults"]["path"] = Value::Null;
    let pipeline = checked(json!({
        "nodes": [use_of("u", "lifted", json!({}))],
        "groups": groups,
    }))?;
    let literal = serde_json::to_value(lit(NULL))?;
    assert_eq!(
        args(&pipeline, "u/k"),
        Some(json!({ "predicates": [literal] }))
    );
    let why = "`defaults`: `path` is null, where text is taken";
    assert_eq!(
        refused(&pipeline, "few"),
        Some(("/defaults".to_owned(), why.to_owned()))
    );
    Ok(())
}

#[test]
fn a_default_may_be_an_object_where_the_hole_takes_one() -> Result<()> {
    let columns = alone("r", "rows", json!({ "columns": { "$arg": "cols" } }));
    let pipeline = checked(json!({
        "nodes": [use_of("u", "table", json!({}))],
        "groups": { "table": {
            "defaults": { "cols": { "n": [1, 2] } },
            "nodes": [columns],
        } },
    }))?;
    assert_eq!(
        args(&pipeline, "u/r"),
        Some(json!({ "columns": { "n": [1, 2] } }))
    );
    assert_eq!(fault_at(&pipeline, "u/r"), None);
    Ok(())
}

#[test]
fn the_args_of_a_use_show_what_it_gives_and_then_each_default_it_leaves_out() -> Result<()> {
    let pipeline = checked(json!({
        "nodes": [use_of("u", "few", json!({ "ps": [col("h")] }))],
        "groups": { "few": few() },
    }))?;
    let shown = args(&pipeline, "u");
    let keys: Vec<&str> = shown
        .iter()
        .filter_map(Value::as_object)
        .flat_map(|args| args.keys())
        .map(String::as_str)
        .collect();
    assert_eq!(keys, ["ps", "path", "keep"]);
    let every = json!({ "ps": [col("h")], "path": "in.csv", "keep": col("n") });
    assert_eq!(shown, Some(every));
    Ok(())
}

#[test]
fn a_reference_the_use_gives_wins_over_the_default_and_resolves_as_before() -> Result<()> {
    let given = json!({ "path": { "$value": "file" }, "keep": { "$expr": "big" } });
    let pipeline = checked(json!({
        "nodes": [use_of("u", "few", given)],
        "values": { "file": "v.csv" },
        "expressions": { "big": col("b") },
        "groups": { "few": few() },
    }))?;
    assert_eq!(args(&pipeline, "u/s"), Some(json!({ "path": "v.csv" })));
    assert_eq!(
        args(&pipeline, "u/k"),
        Some(json!({ "predicates": [col("b")] }))
    );
    let every = json!({ "path": "v.csv", "keep": col("b"), "ps": [col("m")] });
    assert_eq!(args(&pipeline, "u"), Some(every));
    Ok(())
}

#[test]
fn the_same_file_with_defaults_gives_the_same_pipeline_and_another_default_another() -> Result<()> {
    let file = json!({ "nodes": [use_of("u", "few", json!({}))], "groups": { "few": few() } });
    assert_eq!(checked(file.clone())?, checked(file.clone())?);
    let mut other = file.clone();
    other["groups"]["few"]["defaults"]["path"] = json!("other.csv");
    assert_ne!(checked(file)?, checked(other)?);
    Ok(())
}
