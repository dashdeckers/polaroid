//! The holes of a group: each typed by its place in a block's args, the group checked alone.

use polaroid_core::{Pipeline, Stage};
use serde_json::{Result, Value, json};

use super::alone;
use crate::check::{checked, fault, node, set};

/// Returns the pointer into the group and the reason of the fault of the holes of `name`.
pub(super) fn refused(
    pipeline: &Pipeline,
    name: &str,
) -> Option<(String, String)> {
    let fault = pipeline
        .holes(&name.into())?
        .err()?;
    assert_eq!((fault.stage, &fault.node), (Stage::Args, &None));
    let at = fault
        .at
        .as_ref()
        .map(|at| {
            at.as_str()
                .to_owned()
        });
    Some((at.unwrap_or_default(), fault.why.clone()))
}

/// Returns the schema of the hole `hole` of the group `name`.
fn schema(
    pipeline: &Pipeline,
    name: &str,
    hole: &str,
) -> Value {
    pipeline
        .holes(&name.into())
        .and_then(|holes| holes.ok())
        .map(|holes| holes["properties"][hole].clone())
        .unwrap_or_default()
}

/// Returns the groups whose holes take a text, an expression, and a list in an entry of a map.
fn kinds() -> Value {
    let scan = alone("s", "scan", json!({ "path": { "$arg": "path" } }));
    let filter = alone("f", "filter", json!({ "predicates": [{ "$arg": "keep" }] }));
    let rows = alone("r", "rows", json!({ "columns": { "n": { "$arg": "ns" } } }));
    let passed = set(
        node("u", "scan_it", json!([])),
        "with",
        json!({ "path": { "$arg": "file" } }),
    );
    let gives = set(
        alone("g", "filter", json!({ "predicates": [{ "$arg": "p" }] })),
        "with",
        json!({ "p": { "$arg": "keep" } }),
    );
    let lists = alone("l", "filter", json!({ "predicates": { "$arg": "ns" } }));
    json!({
        "scan_it": { "nodes": [scan.clone()] },
        "kinds": { "nodes": [scan, filter, rows.clone()] },
        "passes": { "nodes": [passed] },
        "gives": { "nodes": [gives] },
        "lists": { "nodes": [rows, lists] },
    })
}

#[test]
fn a_hole_of_a_group_takes_the_schema_of_its_place_in_a_block() -> Result<()> {
    let pipeline = checked(json!({ "nodes": [], "groups": kinds() }))?;
    let holes = pipeline
        .holes(&"kinds".into())
        .and_then(|holes| holes.ok());
    assert_eq!(
        holes.map(|holes| &holes["required"]),
        Some(&json!(["path", "keep", "ns"]))
    );
    assert_eq!(
        schema(&pipeline, "kinds", "path"),
        json!({ "type": "string" })
    );
    assert_eq!(
        schema(&pipeline, "kinds", "keep"),
        json!({ "$ref": "#/$defs/Expr" })
    );
    // a hole in an entry of a map takes the schema of its entries
    assert_eq!(schema(&pipeline, "kinds", "ns")["type"], "array");
    // a hole passed on to a use, or to a hole the node itself has, takes that hole's schema
    assert_eq!(
        schema(&pipeline, "passes", "file"),
        json!({ "type": "string" })
    );
    assert_eq!(
        schema(&pipeline, "gives", "keep"),
        json!({ "$ref": "#/$defs/Expr" })
    );
    // one hole in two places of the same kind takes both schemas
    let lists = schema(&pipeline, "lists", "ns");
    let both = [
        &schema(&pipeline, "kinds", "ns"),
        &json!({ "type": "array", "items": { "$ref": "#/$defs/Expr" } }),
    ];
    assert_eq!(
        lists["allOf"]
            .as_array()
            .map(|all| all
                .iter()
                .collect::<Vec<_>>()),
        Some(both.to_vec())
    );
    Ok(())
}

#[test]
fn two_places_of_different_kinds_are_refused_whichever_comes_first() -> Result<()> {
    let scan = alone("s", "scan", json!({ "path": { "$arg": "x" } }));
    let filter = alone("f", "filter", json!({ "predicates": [{ "$arg": "x" }] }));
    let used = set(
        node("u", "scan_it", json!([])),
        "with",
        json!({ "path": { "$arg": "x" } }),
    );
    let mut groups = kinds();
    groups["sf"] = json!({ "nodes": [scan, filter] });
    groups["fs"] = json!({ "nodes": [filter, scan] });
    groups["uf"] = json!({ "nodes": [used, filter] });
    groups["fu"] = json!({ "nodes": [filter, used] });
    let pipeline = checked(json!({ "nodes": [], "groups": groups }))?;
    let text = "`$x` stands where text is taken, and where an expression";
    let expression = "`$x` stands where an expression is taken, and where text";
    let cases = [
        ("sf", "/nodes/1/args/predicates/0", text),
        ("fs", "/nodes/1/args/path", expression),
        ("uf", "/nodes/1/args/predicates/0", text),
        ("fu", "/nodes/1/with/path", expression),
    ];
    for (name, at, why) in cases {
        let expected = Some((at.to_owned(), why.to_owned()));
        assert_eq!(refused(&pipeline, name), expected, "{name}");
    }
    Ok(())
}

#[test]
fn a_group_is_checked_alone_with_a_pointer_into_the_group() -> Result<()> {
    let mut groups = kinds();
    groups["named"] =
        json!({ "nodes": [alone("k", "scan", json!({ "path": { "$value": "gone" } }))] });
    groups["short"] = json!({ "nodes": [node("u", "scan_it", json!([]))] });
    groups["round"] = json!({ "nodes": [node("u", "round", json!([]))] });
    groups["wraps"] = json!({ "nodes": [node("u", "named", json!([]))] });
    let pipeline = checked(json!({ "nodes": [], "groups": groups }))?;
    let at = |at: &str, why: &str| Some((at.to_owned(), why.to_owned()));
    assert_eq!(
        refused(&pipeline, "named"),
        at("/nodes/0/args/path", "no value is called 'gone'")
    );
    assert_eq!(
        refused(&pipeline, "short"),
        at("/nodes/0", "`scan_it` takes `path`, which is not given")
    );
    assert_eq!(
        refused(&pipeline, "round"),
        at("/nodes/0", "`round` uses `round`")
    );
    // a fault of a group it uses is at the use, after the name of that group
    assert_eq!(
        refused(&pipeline, "wraps"),
        at("/nodes/0", "`named`: no value is called 'gone'")
    );
    Ok(())
}

#[test]
fn a_faulty_group_asks_for_no_hole_and_its_use_says_why() -> Result<()> {
    let groups = json!({ "named": { "nodes": [
        alone("k", "scan", json!({ "path": { "$value": "gone" } })),
        alone("w", "scan", json!({ "path": { "$arg": "w" } })),
    ] } });
    let pipeline = checked(json!({
        "nodes": [set(node("faulty", "named", json!([])), "with", json!({ "tax": 1 }))],
        "groups": groups,
    }))?;
    let why = "`named`: no value is called 'gone'";
    assert_eq!(
        fault(&pipeline, "faulty"),
        Some((Stage::Args, why.to_owned()))
    );
    Ok(())
}
