//! Defaults and nested groups: each use fills its own group's holes, and nothing is inherited.

use polaroid_core::Stage;
use serde_json::{Result, json};

use super::holes;
use crate::check::read::uses::{holed, use_of};
use crate::check::{args, checked, fault, fault_at};

#[test]
fn a_default_fills_a_hole_that_only_an_inner_use_passes_on() -> Result<()> {
    let mut groups = holed();
    groups["outer"] = json!({
        "defaults": { "file": "x.csv" },
        "nodes": [use_of("e", "holed", json!({ "path": { "$arg": "file" } }))],
    });
    let pipeline =
        checked(json!({ "nodes": [use_of("o", "outer", json!({}))], "groups": groups }))?;
    assert_eq!(args(&pipeline, "o"), Some(json!({ "file": "x.csv" })));
    assert_eq!(args(&pipeline, "o/e"), Some(json!({ "path": "x.csv" })));
    assert_eq!(args(&pipeline, "o/e/s"), Some(json!({ "path": "x.csv" })));
    Ok(())
}

#[test]
fn a_hole_passed_on_to_an_inner_use_does_not_take_the_inner_default() -> Result<()> {
    let mut groups = holed();
    groups["holed"]["defaults"] = json!({ "path": "in.csv" });
    groups["outer"] =
        json!({ "nodes": [use_of("e", "holed", json!({ "path": { "$arg": "file" } }))] });
    let pipeline =
        checked(json!({ "nodes": [use_of("o", "outer", json!({}))], "groups": groups }))?;
    let why = "`outer` takes `file`, which is not given";
    assert_eq!(fault(&pipeline, "o"), Some((Stage::Args, why.to_owned())));
    let file = json!({ "type": "string" });
    assert_eq!(
        holes(&pipeline, "outer"),
        Some(json!({ "type": "object", "properties": { "file": file }, "required": ["file"] }))
    );
    Ok(())
}

#[test]
fn a_use_inside_a_group_that_leaves_out_a_hole_with_a_default_gets_the_default() -> Result<()> {
    let mut groups = holed();
    groups["holed"]["defaults"] = json!({ "path": "in.csv" });
    groups["outer"] = json!({ "nodes": [use_of("e", "holed", json!({}))] });
    let pipeline =
        checked(json!({ "nodes": [use_of("o", "outer", json!({}))], "groups": groups }))?;
    assert_eq!(args(&pipeline, "o/e"), Some(json!({ "path": "in.csv" })));
    assert_eq!(args(&pipeline, "o/e/s"), Some(json!({ "path": "in.csv" })));
    assert_eq!(fault_at(&pipeline, "o"), None);
    let none = json!({ "type": "object", "properties": {}, "required": [] });
    assert_eq!(holes(&pipeline, "outer"), Some(none));
    Ok(())
}
