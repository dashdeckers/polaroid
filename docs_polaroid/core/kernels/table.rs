//! The table of kernels: its entries in order, the first of a name, and schemas with their defs.

use std::path::Path;

use polaroid_core::kernels::{Takes, kernel, refused};
use polaroid_core::{Kernels, check};
use serde_json::{Result, Value, json};

use super::{keep, kernels, kwargs, one};
use crate::blocks::registry;
use crate::check::document;

#[test]
fn the_table_lists_each_kernel_with_what_it_takes_in_the_order_given() {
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
        .map(|(_, takes)| takes.cloned());
    let mut how = kwargs(json!({ "how": { "$ref": "#/$defs/How" } }), json!(["how"]));
    how["$defs"] = json!({ "How": { "type": "string", "enum": ["first", "last"] } });
    let takes = Takes {
        inputs: vec!["column".to_owned()],
        kwargs: how,
    };
    assert_eq!(pick, Some(Ok(takes)));
    let off = table
        .list()
        .last()
        .map(|(_, takes)| takes.err());
    assert_eq!(off, Some(Some("the plugin `off` is found and not loaded")));
}

#[test]
fn a_ref_back_into_its_own_def_is_cut_and_one_that_names_no_def_takes_anything() -> Result<()> {
    let tree = json!({
        "properties": {
            "tree": { "$ref": "#/$defs/Tree" },
            "gone": { "$ref": "#/$defs/Gone", "description": "kept" },
        },
        "$defs": { "Tree": { "type": "array", "items": { "$ref": "#/$defs/Tree" } } },
    });
    let table = Kernels::new([kernel(
        "t.tree",
        &["column"],
        &tree,
        |inputs, _| one(inputs),
    )]);
    let cut = json!({
        "properties": {
            "tree": { "$ref": "#/$defs/Tree" },
            "gone": { "$ref": "#/$defs/Gone", "description": "kept" },
        },
        "$defs": { "Tree": { "type": "array", "items": {} } },
    });
    let listed: Vec<_> = table
        .list()
        .map(|(_, takes)| takes.map(|takes| takes.kwargs.clone()))
        .collect();
    assert_eq!(listed, [Ok(cut)]);
    let given = json!({ "tree": [[["deep"]]], "gone": 5 });
    let call = json!({ "$kernel": "t.tree", "inputs": [{ "Column": "n" }], "kwargs": given });
    let pipeline = check(
        &document(json!({ "nodes": [keep("k", call)] }))?,
        &registry(),
        &table,
        Some(Path::new("")),
    );
    assert_eq!(
        pipeline
            .faults()
            .count(),
        0
    );
    Ok(())
}

#[test]
fn a_deep_schema_whose_defs_are_shared_is_checked_at_once_and_its_hole_cuts_the_refs_below_it()
-> Result<()> {
    let depth = 64;
    let mut defs: serde_json::Map<String, Value> = (0..depth)
        .map(|level| {
            let next = json!({ "$ref": format!("#/$defs/D{}", level + 1) });
            let def = json!({ "type": "object", "properties": { "a": next, "b": next } });
            (format!("D{level}"), def)
        })
        .collect();
    defs.insert(format!("D{depth}"), json!({ "type": "number" }));
    let deep = json!({ "$ref": "#/$defs/D0", "$defs": defs });
    let table = Kernels::new([kernel(
        "t.deep",
        &["column"],
        &deep,
        |inputs, _| one(inputs),
    )]);
    let call = |kwargs: Value| json!({ "$kernel": "t.deep", "inputs": [{ "Column": "n" }], "kwargs": kwargs });
    let file = json!({
        "nodes": [
            keep("k", call(json!({ "a": { "b": {} } }))),
            { "id": "u", "block": "g", "with": { "x": { "a": {} } } },
        ],
        "groups": { "g": { "nodes": [keep("f", call(json!({ "$arg": "x" })))] } },
    });
    let pipeline = check(&document(file)?, &registry(), &table, Some(Path::new("")));
    assert_eq!(
        pipeline
            .faults()
            .count(),
        0
    );
    let holes = pipeline
        .holes(&"g".into())
        .and_then(|holes| holes.ok());
    let x = holes.map(|holes| holes["properties"]["x"]["properties"].clone());
    assert_eq!(x, Some(json!({ "a": {}, "b": {} })));
    Ok(())
}

#[test]
fn a_name_given_twice_keeps_its_first_entry() {
    let none = kwargs(json!({}), json!([]));
    let table = Kernels::new([
        refused("a", "is gone"),
        kernel("b", &["column"], &none, |inputs, _| one(inputs)),
        kernel("a", &["column"], &none, |inputs, _| one(inputs)),
    ]);
    let listed: Vec<_> = table
        .list()
        .map(|(name, takes)| (name, takes.err()))
        .collect();
    assert_eq!(
        listed,
        [
            ("a", Some("is gone")),
            ("b", None)
        ]
    );
}

#[test]
fn a_refusal_covers_each_name_of_its_family_that_has_no_entry_of_its_own() -> Result<()> {
    let none = kwargs(json!({}), json!([]));
    let table = Kernels::new([
        refused("off", "is off"),
        kernel("off.sum", &["column"], &none, |inputs, _| {
            Ok(one(inputs)?.sum())
        }),
    ]);
    let call = |name: &str| json!({ "$kernel": name, "inputs": [{ "Column": "n" }] });
    let file = json!({ "nodes": [keep("own", call("off.sum")), keep("other", call("off.max"))] });
    let pipeline = check(&document(file)?, &registry(), &table, Some(Path::new("")));
    let faults: Vec<String> = pipeline
        .faults()
        .map(|fault| fault.why.clone())
        .collect();
    assert_eq!(faults, ["`off.max`: is off"]);
    Ok(())
}
