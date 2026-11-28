//! An `enabled` refused, and a node that is not enabled with faults as if it ran.

use polaroid_core::{Pipeline, Stage, State};
use serde_json::json;

use super::{enabled, state};
use crate::check::{checked, fault_at, node, set};
use crate::pipeline::{Result, rows};

/// Returns the reason of the fault of the node `id`, which is at stage `Args` and at no arg.
fn why(
    pipeline: &Pipeline,
    id: &str,
) -> Option<String> {
    let (stage, at, why) = fault_at(pipeline, id)?;
    assert_eq!((stage, at), (Stage::Args, None));
    Some(why)
}

#[test]
fn an_enabled_that_is_not_true_or_false_is_a_fault_of_the_node_at_no_arg() -> Result {
    let keep = |id: &str| node(id, "filter", json!(["rows/frame"]));
    let pipeline = checked(json!({
        "nodes": [
            rows("rows"),
            set(keep("number"), "enabled", json!(1)),
            set(keep("word"), "enabled", json!({ "$value": "word" })),
            set(keep("gone"), "enabled", json!({ "$value": "gone" })),
        ],
        "values": { "word": "yes" },
    }))?;
    let cases = [
        (
            "number",
            "`enabled` is the number 1, where true or false is taken",
        ),
        (
            "word",
            "`enabled` is the text \"yes\", where true or false is taken",
        ),
        ("gone", "`enabled`: no value is called 'gone'"),
    ];
    for (id, said) in cases {
        assert_eq!(why(&pipeline, id).as_deref(), Some(said), "{id}");
    }
    assert_eq!(enabled(&pipeline, "number"), Some(true));
    Ok(())
}

#[test]
fn a_node_with_no_input_or_more_than_one_output_must_be_enabled() -> Result {
    let split = node("split", "split", json!(["scan/frame"]));
    let pipeline = checked(json!({
        "nodes": [
            set(node("scan", "scan", json!([])), "enabled", json!(false)),
            set(split, "enabled", json!({ "$value": "yes" })),
            set(node("use", "pass", json!(["scan/frame"])), "enabled", json!(false)),
        ],
        "values": { "yes": true },
        "groups": { "pass": { "nodes": [
            node("in", "input", json!([])),
            node("out", "output", json!(["in/frame"])),
        ] } },
    }))?;
    // `split` is refused though its `enabled` resolves to true
    let cases = [
        ("scan", "`enabled`: `scan` has no input to pass on"),
        (
            "split",
            "`enabled`: `split` has 2 outputs, and a node that is not enabled has one",
        ),
        ("use", "`enabled`: a use of a group is always enabled"),
    ];
    for (id, said) in cases {
        assert_eq!(why(&pipeline, id).as_deref(), Some(said), "{id}");
    }
    assert_eq!(enabled(&pipeline, "scan"), Some(true));
    Ok(())
}

#[test]
fn a_node_that_is_not_enabled_is_checked_as_if_it_ran() -> Result {
    let bad = node("bad", "filter", json!(["rows/frame"]));
    let pipeline = checked(json!({ "nodes": [
        rows("rows"),
        set(set(bad, "args", json!({ "predicates": [] })), "enabled", json!(false)),
        set(node("half", "join", json!(["rows/frame", null])), "enabled", json!(false)),
    ] }))?;
    let why = "a filter needs a predicate".to_owned();
    assert_eq!(
        fault_at(&pipeline, "bad"),
        Some((Stage::Args, Some("/predicates".to_owned()), why))
    );
    assert!(matches!(
        state(&pipeline, "half"),
        Some(State::Incomplete(fault)) if fault.why == "input 'right' is not wired"
    ));
    // the switch resolved to false, so the faulty node says it is not enabled
    assert_eq!(enabled(&pipeline, "bad"), Some(false));
    Ok(())
}
