//! Skipping a node: it hands its first input on, and is checked as if it ran.

mod refused;

use polaroid_core::{Document, Pipeline, State};
use serde_json::{Value, json};

use crate::check::{checked, node, set};
use crate::pipeline::{Result, collected, frame, rows};
use crate::temporary;

/// Returns whether the node `id` is skipped.
fn skipped(
    pipeline: &Pipeline,
    id: &str,
) -> Option<bool> {
    pipeline
        .node(&id.into())
        .map(|node| node.skip)
}

/// Returns the state of the node `id`.
fn state<'a>(
    pipeline: &'a Pipeline,
    id: &str,
) -> Option<&'a State> {
    pipeline
        .node(&id.into())
        .map(|node| &node.state)
}

#[test]
fn a_use_gives_skip_through_a_hole_that_takes_true_or_false() -> Result {
    let maybe = |id: &str, off: bool| {
        let maybe = node(id, "maybe", json!(["rows/frame"]));
        set(maybe, "with", json!({ "off": off }))
    };
    let keep = node("keep", "filter", json!(["in/frame"]));
    let pipeline = checked(json!({
        "nodes": [
            set(rows("rows"), "args", json!({ "columns": { "n": [0, 1, 2] } })),
            maybe("on", false),
            maybe("off", true),
        ],
        "groups": { "maybe": { "nodes": [
            node("in", "input", json!([])),
            set(keep, "skip", json!({ "$arg": "off" })),
            node("out", "output", json!(["keep/frame"])),
        ] } },
    }))?;
    assert_eq!(skipped(&pipeline, "on/keep"), Some(false));
    assert_eq!(skipped(&pipeline, "off/keep"), Some(true));
    // the filter keeps `n > 0`
    assert_eq!(
        collected(&pipeline, &["on/out", "off/out"]),
        [
            Ok(vec![1, 2]),
            Ok(vec![0, 1, 2])
        ]
    );
    let holes = pipeline.holes(&"maybe".into());
    let off = holes.and_then(|holes| holes.ok()?["properties"].get("off"));
    assert_eq!(off, Some(&json!({ "type": "boolean" })));
    Ok(())
}

#[test]
fn skip_is_false_unless_the_file_says_otherwise_and_false_is_not_written() -> Result {
    let document: Document = serde_json::from_value(json!({
        "polars": "0.55.2",
        "nodes": [
            node("plain", "filter", json!([])),
            set(node("off", "filter", json!([])), "skip", json!(false)),
            set(node("on", "filter", json!([])), "skip", json!(true)),
        ],
        "outputs": [],
    }))?;
    let read: Vec<&Value> = document
        .nodes
        .iter()
        .map(|node| &node.skip)
        .collect();
    assert_eq!(read, [false, false, true]);
    let path = temporary();
    document.save(&path)?;
    let saved: Value = serde_json::from_str(&std::fs::read_to_string(&path)?)?;
    std::fs::remove_file(&path)?;
    let written: Vec<Option<&Value>> = saved["nodes"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|node| node.get("skip"))
        .collect();
    assert_eq!(written, [None, None, Some(&json!(true))]);
    Ok(())
}

#[test]
fn a_skipped_node_hands_its_first_input_on_and_its_plan_is_never_called() -> Result {
    // the join's `plan` refuses, for there is no `gone`, and `panics` panics in `plan`
    let join = node("join", "join", json!(["small/frame", "rows/frame"]));
    let panics = node("panics", "panics", json!(["rows/frame"]));
    let pipeline = checked(json!({ "nodes": [
        rows("rows"),
        set(rows("small"), "args", json!({ "columns": { "n": [7], "m": [8] } })),
        set(set(join, "args", json!({ "on": "gone" })), "skip", json!(true)),
        set(set(panics, "args", json!({ "during": "plan" })), "skip", json!(true)),
    ] }))?;
    for id in ["join", "panics"] {
        assert_eq!(state(&pipeline, id), Some(&State::Sound), "{id}");
    }
    assert_eq!(
        pipeline.columns(&frame("join/frame")),
        pipeline.columns(&frame("small/frame"))
    );
    assert_eq!(
        collected(&pipeline, &["join/frame", "panics/frame"]),
        [Ok(vec![7]), Ok(vec![1, 2, 3])]
    );
    Ok(())
}

#[test]
fn a_skipped_writer_writes_nothing_and_clashes_with_no_one() -> Result {
    let save = |id: &str| {
        let save = node(id, "save_csv", json!(["rows/frame"]));
        set(save, "args", json!({ "path": "out.csv" }))
    };
    let pipeline = checked(json!({ "nodes": [
        rows("rows"),
        save("kept"),
        set(save("skipped"), "skip", json!(true)),
    ] }))?;
    let writes: Vec<String> = pipeline
        .writes()
        .map(|writing| {
            writing
                .frame
                .node
                .to_string()
        })
        .collect();
    assert_eq!(writes, ["kept"]);
    for id in ["kept", "skipped"] {
        assert_eq!(state(&pipeline, id), Some(&State::Sound), "{id}");
    }
    Ok(())
}
