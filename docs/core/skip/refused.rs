//! A `skip` refused, and a skipped node that has faults as if it ran.

use polaroid_core::{Pipeline, Stage, State};
use serde_json::json;

use super::{skipped, state};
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
fn a_skip_that_is_not_true_or_false_is_a_fault_of_the_node_at_no_arg() -> Result {
    let keep = |id: &str| node(id, "filter", json!(["rows/frame"]));
    let pipeline = checked(json!({
        "nodes": [
            rows("rows"),
            set(keep("number"), "skip", json!(1)),
            set(keep("word"), "skip", json!({ "$value": "word" })),
            set(keep("gone"), "skip", json!({ "$value": "gone" })),
        ],
        "values": { "word": "yes" },
    }))?;
    let cases = [
        (
            "number",
            "`skip` is the number 1, where true or false is taken",
        ),
        (
            "word",
            "`skip` is the text \"yes\", where true or false is taken",
        ),
        ("gone", "`skip`: no value is called 'gone'"),
    ];
    for (id, said) in cases {
        assert_eq!(why(&pipeline, id).as_deref(), Some(said), "{id}");
    }
    assert_eq!(skipped(&pipeline, "number"), Some(false));
    Ok(())
}

#[test]
fn only_a_node_with_an_input_and_one_output_may_be_skipped() -> Result {
    let split = node("split", "split", json!(["scan/frame"]));
    let pipeline = checked(json!({
        "nodes": [
            set(node("scan", "scan", json!([])), "skip", json!(true)),
            set(split, "skip", json!({ "$value": "no" })),
            set(node("use", "pass", json!(["scan/frame"])), "skip", json!(true)),
        ],
        "values": { "no": false },
        "groups": { "pass": { "nodes": [
            node("in", "input", json!([])),
            node("out", "output", json!(["in/frame"])),
        ] } },
    }))?;
    // `split` is refused though its `skip` resolves to false
    let cases = [
        ("scan", "`skip`: `scan` has no input to pass on"),
        (
            "split",
            "`skip`: `split` has 2 outputs, and a skipped node has one",
        ),
        ("use", "`skip`: a use of a group cannot be skipped"),
    ];
    for (id, said) in cases {
        assert_eq!(why(&pipeline, id).as_deref(), Some(said), "{id}");
    }
    assert_eq!(skipped(&pipeline, "scan"), Some(false));
    Ok(())
}

#[test]
fn a_skipped_node_is_checked_as_if_it_ran() -> Result {
    let bad = node("bad", "filter", json!(["rows/frame"]));
    let pipeline = checked(json!({ "nodes": [
        rows("rows"),
        set(set(bad, "args", json!({ "predicates": [] })), "skip", json!(true)),
        set(node("half", "join", json!(["rows/frame", null])), "skip", json!(true)),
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
    // the switch resolved to true, so the faulty node says it is skipped
    assert_eq!(skipped(&pipeline, "bad"), Some(true));
    Ok(())
}
