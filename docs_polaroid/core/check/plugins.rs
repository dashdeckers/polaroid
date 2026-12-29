//! Groups of plugins: used by the name `<plugin>.<group>`, unfolded as a group of the file is.

mod names;
mod refused;

use std::path::Path;

use indexmap::IndexMap;
use polaroid_core::{Document, Group, Name, Pipeline, check};
use serde_json::{Result, Value, json};

use super::{args, document, faults, node, order, reads, set};
use crate::blocks::registry;
use crate::kernels::kernels;

/// Returns the pipeline of `fields`, with the tests' blocks and the plugin `kit` of `groups`.
fn plugged(
    fields: Value,
    groups: Value,
) -> Result<Pipeline> {
    plugins(fields, [("kit", groups)])
}

/// Returns the pipeline of `fields`, with the tests' blocks and each plugin by its groups.
fn plugins<'a>(
    fields: Value,
    plugins: impl IntoIterator<Item = (&'a str, Value)>,
) -> Result<Pipeline> {
    let mut registry = registry();
    for (name, groups) in plugins {
        let groups: IndexMap<Name, Group> = serde_json::from_value(groups)?;
        registry.plugin(name, groups);
    }
    Ok(check(
        &document(fields)?,
        &registry,
        &kernels(),
        Some(Path::new("")),
    ))
}

/// Returns `left > 0`, a predicate a filter takes.
fn positive(left: Value) -> Value {
    json!({ "BinaryExpr": { "left": left, "op": "Gt", "right": { "Literal": { "Dyn": { "Int": 0 } } } } })
}

/// Returns the predicates of a filter that keeps the rows where `n > 0`.
fn kept() -> Option<Value> {
    Some(json!({ "predicates": [positive(json!({ "Column": "n" }))] }))
}

/// Returns a group of an `input` node `rows`, a filter `kept` by `left > 0`, an `output` `frame`.
fn keeps(left: Value) -> Value {
    let predicate = positive(left);
    json!({ "nodes": [
        node("rows", "input", json!([])),
        set(node("kept", "filter", json!(["rows/frame"])), "args", json!({ "predicates": [predicate] })),
        node("frame", "output", json!(["kept/frame"])),
    ] })
}

/// Returns the groups of `kit`: `keep`, whose filter keeps by the hole `$keep`, and `more`.
fn kit() -> Value {
    json!({
        "keep": keeps(json!({ "$arg": "keep" })),
        "more": { "nodes": [
            node("rows", "input", json!([])),
            set(node("first", "kit.keep", json!(["rows/frame"])), "with", json!({ "keep": { "$arg": "by" } })),
            node("frame", "output", json!(["first/frame"])),
        ] },
    })
}

/// Returns a file of a source `a`, a use `s` of `block` over it with `with`, and `top` over `s`.
fn file(
    block: &str,
    with: Value,
) -> Value {
    json!({ "nodes": [
        node("a", "scan", json!([])),
        set(node("s", block, json!(["a/frame"])), "with", with),
        node("top", "filter", json!(["s/frame"])),
    ] })
}

#[test]
fn a_node_uses_a_group_of_a_plugin_by_its_name_and_it_unfolds_as_a_group_of_the_file_does()
-> Result<()> {
    let pipeline = plugged(
        file("kit.keep", json!({ "keep": { "Column": "n" } })),
        kit(),
    )?;
    assert_eq!(order(&pipeline), "a s s/rows s/kept s/frame top");
    assert_eq!(reads(&pipeline, "s/rows"), [Some("a/frame".to_owned())]);
    assert_eq!(
        reads(&pipeline, "top"),
        [Some(
            "s/frame/frame".to_owned()
        )]
    );
    let used = pipeline.node(&"s".into());
    assert_eq!(
        used.map(|node| (node.block.as_str(), node.is_use)),
        Some(("kit.keep", true))
    );
    assert_eq!(args(&pipeline, "s/kept"), kept());
    assert_eq!(faults(&pipeline), Vec::<String>::new());
    Ok(())
}

#[test]
fn a_group_of_a_plugin_is_used_inside_a_group_of_the_file_and_its_holes_are_given_through_the_use_above()
-> Result<()> {
    let mut fields = file("trim", json!({ "k": { "Column": "n" } }));
    fields["groups"] = json!({ "trim": { "nodes": [
        node("rows", "input", json!([])),
        set(node("few", "kit.keep", json!(["rows/frame"])), "with", json!({ "keep": { "$arg": "k" } })),
        node("frame", "output", json!(["few/frame"])),
    ] } });
    let pipeline = plugged(fields, kit())?;
    assert_eq!(
        order(&pipeline),
        "a s s/rows s/few s/few/rows s/few/kept s/few/frame s/frame top"
    );
    assert_eq!(args(&pipeline, "s/few/kept"), kept());
    assert_eq!(faults(&pipeline), Vec::<String>::new());
    Ok(())
}

#[test]
fn a_group_of_a_plugin_uses_another_by_its_name() -> Result<()> {
    let pipeline = plugged(file("kit.more", json!({ "by": { "Column": "n" } })), kit())?;
    assert_eq!(
        reads(&pipeline, "s/first/kept"),
        [Some(
            "s/first/rows/frame".to_owned()
        )]
    );
    assert_eq!(args(&pipeline, "s/first/kept"), kept());
    assert_eq!(faults(&pipeline), Vec::<String>::new());
    Ok(())
}

#[test]
fn the_holes_of_a_group_of_a_plugin_are_typed_under_its_name_with_its_defaults() -> Result<()> {
    let mut groups = kit();
    groups["keep"]["defaults"] = json!({ "keep": { "Column": "n" } });
    let pipeline = plugged(file("kit.keep", json!({})), groups)?;
    let holes = pipeline
        .holes(&"kit.keep".into())
        .and_then(|holes| holes.ok())
        .cloned();
    let keep = json!({ "$ref": "#/$defs/Expr", "default": { "Column": "n" } });
    assert_eq!(
        holes.map(|holes| holes["properties"]["keep"].clone()),
        Some(keep)
    );
    assert_eq!(args(&pipeline, "s/kept"), kept());
    assert_eq!(faults(&pipeline), Vec::<String>::new());
    Ok(())
}

#[test]
fn a_file_that_uses_a_group_of_a_plugin_saves_its_name_only() -> Result<()> {
    let fields = file("kit.keep", json!({ "keep": { "Column": "n" } }));
    let document: Document = document(fields.clone())?;
    let saved = serde_json::to_value(&document)?;
    assert_eq!(saved["nodes"][1], fields["nodes"][1]);
    assert_eq!(saved.get("groups"), None);
    Ok(())
}

#[test]
fn adding_a_plugin_again_replaces_its_groups() -> Result<()> {
    let mut registry = registry();
    let groups = |value: Value| serde_json::from_value::<IndexMap<Name, Group>>(value);
    registry.plugin("kit", groups(kit())?);
    registry.plugin(
        "kit",
        groups(json!({ "other": keeps(json!({ "Column": "n" })) }))?,
    );
    let fields = json!({ "nodes": [
        node("gone", "kit.keep", json!([])),
        node("here", "kit.other", json!([])),
    ] });
    let pipeline = check(
        &document(fields)?,
        &registry,
        &kernels(),
        Some(Path::new("")),
    );
    assert_eq!(
        faults(&pipeline),
        ["gone: the plugin `kit` has no group `keep`"]
    );
    let names: Vec<&str> = registry
        .groups()
        .map(|(name, _)| name.as_str())
        .collect();
    assert_eq!(names, ["kit.other"]);
    Ok(())
}
