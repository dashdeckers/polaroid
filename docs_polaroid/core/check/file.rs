//! The faults of the whole file, which `check` finds before it looks at any node.

mod library;

use polaroid_core::Stage;
use polars::VERSION;
use serde_json::{Result, Value, json};

use super::{checked, document, faults, node, set};

/// Returns the reason of each fault of `fields`; each is a fault of the whole file.
pub(super) fn refused(fields: Value) -> Result<Vec<String>> {
    let pipeline = checked(fields)?;
    let whole = |stage, node: &Option<_>, at: &Option<_>| {
        stage == Stage::File && node.is_none() && at.is_none()
    };
    Ok(pipeline
        .faults()
        .filter(|fault| whole(fault.stage, &fault.node, &fault.at))
        .map(|fault| fault.why.clone())
        .collect())
}

/// Returns a source `id`.
fn scan(id: &str) -> Value {
    node(id, "scan", json!([]))
}

#[test]
fn a_file_for_another_version_of_polars_is_refused() -> Result<()> {
    let why = format!("the file is for Polars 0.20.0, and this is Polars {VERSION}");
    let old = json!({ "polars": "0.20.0", "nodes": [] });
    assert_eq!(refused(old)?, [why]);
    Ok(())
}

#[test]
fn an_id_is_refused_in_the_file_and_in_each_group() -> Result<()> {
    let twice = json!({ "nodes": [scan("a"), scan("a")] });
    assert_eq!(refused(twice)?, ["two nodes have the id `a`"]);
    // in a group, the reason starts with the group
    let inner = json!({ "nodes": [], "groups": { "g": { "nodes": [scan("x/y")] } } });
    assert_eq!(refused(inner)?, ["group `g`: the id `x/y` holds a `/`"]);
    // one id in the file and in a group is no fault
    let apart = json!({ "nodes": [scan("a")], "groups": { "g": { "nodes": [scan("a")] } } });
    assert_eq!(refused(apart)?, Vec::<String>::new());
    Ok(())
}

#[test]
fn a_frame_in_keep_that_names_no_node_of_the_file_is_refused() -> Result<()> {
    let gone = json!({ "nodes": [scan("a")], "keep": ["b/frame"] });
    assert_eq!(
        refused(gone)?,
        ["'b/frame' in `keep` names no node of the file"]
    );
    // a path names a node of the pipeline, not of the file
    let path = json!({ "nodes": [scan("a")], "keep": ["a/keep/frame"] });
    assert_eq!(
        refused(path)?,
        ["'a/keep/frame' in `keep` names no node of the file"]
    );
    Ok(())
}

#[test]
fn a_frame_in_keep_twice_is_refused() -> Result<()> {
    let twice = json!({ "nodes": [scan("a")], "keep": ["a/frame", "a/frame"] });
    assert_eq!(refused(twice)?, ["'a/frame' is in `keep` twice"]);
    Ok(())
}

#[test]
fn a_name_is_refused_when_it_is_empty_or_shared() -> Result<()> {
    let empty = json!({ "nodes": [], "values": { "": 1 } });
    assert_eq!(refused(empty)?, ["a name is empty"]);
    let shared = json!({
        "nodes": [],
        "expressions": { "rate": { "Column": "r" } },
        "groups": { "rate": { "nodes": [] } },
    });
    assert_eq!(refused(shared)?, ["two things are called `rate`"]);
    Ok(())
}

#[test]
fn a_group_with_the_name_of_a_block_is_refused() -> Result<()> {
    for block in ["filter", "input", "output"] {
        let group = json!({ "nodes": [], "groups": { block: { "nodes": [] } } });
        let why = format!("the group `{block}` has the name of a block");
        assert_eq!(refused(group)?, [why]);
    }
    Ok(())
}

#[test]
fn a_document_says_its_fault_as_a_whole_to_whoever_knows_the_names_of_blocks() -> Result<()> {
    let group = document(json!({ "nodes": [], "groups": { "mine": { "nodes": [] } } }))?;
    assert_eq!(group.refused(|_| false), None);
    let why = group
        .refused(|name| name == "mine")
        .map(|fault| fault.why);
    assert_eq!(
        why.as_deref(),
        Some("the group `mine` has the name of a block")
    );
    Ok(())
}

#[test]
fn a_group_of_the_file_with_a_dot_in_its_name_is_refused() -> Result<()> {
    let group = json!({ "nodes": [], "groups": { "kit.keep": { "nodes": [] } } });
    let why = "the group `kit.keep` has a `.`, which only a group of a plugin has";
    assert_eq!(refused(group)?, [why]);
    Ok(())
}

#[test]
fn a_wrong_named_expression_is_a_fault_of_the_file_that_stops_nothing() -> Result<()> {
    let uses = json!({ "predicates": [{ "$expr": "three" }] });
    let pipeline = checked(json!({
        "nodes": [
            scan("a"),
            set(node("uses", "filter", json!(["a/frame"])), "args", uses),
        ],
        "expressions": {
            "three": 3,
            // one with a hole or a name in it is read only where a node uses it
            "open": { "Alias": [{ "$arg": "x" }] },
            "named": { "Alias": [{ "$expr": "three" }] },
        },
    }))?;
    let why = "`three` is no expression: ";
    let found = faults(&pipeline);
    assert_eq!(found.len(), 2, "{found:?}");
    assert!(found[0].starts_with(why), "{found:?}");
    assert!(
        found[1].starts_with(&format!("uses, at /predicates/0: {why}")),
        "{found:?}"
    );
    // the faults of the file are told apart from those of its nodes
    let whole = pipeline.file();
    assert!(
        matches!(whole, [fault] if fault.why.starts_with(why)),
        "{whole:?}"
    );
    Ok(())
}

#[test]
fn a_refused_file_gives_a_pipeline_with_its_first_fault_and_no_nodes() -> Result<()> {
    let pipeline = checked(json!({
        "polars": "0.20.0",
        "nodes": [scan("a"), scan("a")],
    }))?;
    assert_eq!(pipeline.order(), []);
    assert_eq!(pipeline.node(&"a".into()), None);
    let faults: Vec<&str> = pipeline
        .faults()
        .map(|fault| fault.why.as_str())
        .collect();
    let why = format!("the file is for Polars 0.20.0, and this is Polars {VERSION}");
    assert_eq!(faults, [why]);
    Ok(())
}
