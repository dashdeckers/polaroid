//! A node that is not enabled: it hands its first input on, and is checked as if it ran.

mod refused;

use polaroid_core::{Document, Pipeline, State};
use serde_json::{Value, json};

use crate::check::{checked, node, set};
use crate::pipeline::{Result, collected, frame, rows};
use crate::temporary;

/// Returns whether the node `id` is enabled.
fn enabled(
    pipeline: &Pipeline,
    id: &str,
) -> Option<bool> {
    pipeline
        .node(&id.into())
        .map(|node| node.enabled)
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
fn a_use_gives_enabled_through_a_hole_that_takes_true_or_false() -> Result {
    let maybe = |id: &str, on: bool| {
        let maybe = node(id, "maybe", json!(["rows/frame"]));
        set(maybe, "with", json!({ "on": on }))
    };
    let keep = node("keep", "filter", json!(["in/frame"]));
    let pipeline = checked(json!({
        "nodes": [
            set(rows("rows"), "args", json!({ "columns": { "n": [0, 1, 2] } })),
            maybe("on", true),
            maybe("off", false),
        ],
        "groups": { "maybe": { "nodes": [
            node("in", "input", json!([])),
            set(keep, "enabled", json!({ "$arg": "on" })),
            node("out", "output", json!(["keep/frame"])),
        ] } },
    }))?;
    assert_eq!(enabled(&pipeline, "on/keep"), Some(true));
    assert_eq!(enabled(&pipeline, "off/keep"), Some(false));
    // the filter keeps `n > 0`
    assert_eq!(
        collected(&pipeline, &["on/out", "off/out"]),
        [
            Ok(vec![1, 2]),
            Ok(vec![0, 1, 2])
        ]
    );
    let holes = pipeline.holes(&"maybe".into());
    let on = holes.and_then(|holes| holes.ok()?["properties"].get("on"));
    assert_eq!(on, Some(&json!({ "type": "boolean" })));
    Ok(())
}

#[test]
fn a_step_of_a_group_is_switched_off_through_an_enabled_hole_whose_default_is_true() -> Result {
    let keep = node("keep", "filter", json!(["in/frame"]));
    let use_of =
        |id: &str, with: Value| set(node(id, "maybe", json!(["rows/frame"])), "with", with);
    let pipeline = checked(json!({
        "nodes": [
            set(rows("rows"), "args", json!({ "columns": { "n": [0, 1, 2] } })),
            use_of("left", json!({})),
            use_of("off", json!({ "on": false })),
        ],
        "groups": { "maybe": { "defaults": { "on": true }, "nodes": [
            node("in", "input", json!([])),
            set(keep, "enabled", json!({ "$arg": "on" })),
            node("out", "output", json!(["keep/frame"])),
        ] } },
    }))?;
    assert_eq!(enabled(&pipeline, "left/keep"), Some(true));
    assert_eq!(enabled(&pipeline, "off/keep"), Some(false));
    assert_eq!(
        collected(&pipeline, &["left/out", "off/out"]),
        [
            Ok(vec![1, 2]),
            Ok(vec![0, 1, 2])
        ]
    );
    let holes = pipeline.holes(&"maybe".into());
    let on = holes.and_then(|holes| holes.ok()?["properties"].get("on"));
    assert_eq!(on, Some(&json!({ "type": "boolean", "default": true })));
    Ok(())
}

#[test]
fn enabled_is_true_unless_the_file_says_otherwise_and_true_is_not_written() -> Result {
    let document: Document = serde_json::from_value(json!({
        "polars": "0.55.2",
        "nodes": [
            node("plain", "filter", json!([])),
            set(node("on", "filter", json!([])), "enabled", json!(true)),
            set(node("off", "filter", json!([])), "enabled", json!(false)),
        ],
        "outputs": [],
    }))?;
    let read: Vec<&Value> = document
        .nodes
        .iter()
        .map(|node| &node.enabled)
        .collect();
    assert_eq!(read, [true, true, false]);
    let path = temporary();
    document.save(&path)?;
    let saved: Value = serde_json::from_str(&std::fs::read_to_string(&path)?)?;
    std::fs::remove_file(&path)?;
    let written: Vec<Option<&Value>> = saved["nodes"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|node| node.get("enabled"))
        .collect();
    assert_eq!(
        written,
        [
            None,
            None,
            Some(&json!(false))
        ]
    );
    Ok(())
}

#[test]
fn a_node_that_is_not_enabled_hands_its_first_input_on_and_its_plan_is_never_called() -> Result {
    // the join's `plan` refuses, for there is no `gone`, and `panics` panics in `plan`
    let join = node("join", "join", json!(["small/frame", "rows/frame"]));
    let panics = node("panics", "panics", json!(["rows/frame"]));
    let pipeline = checked(json!({ "nodes": [
        rows("rows"),
        set(rows("small"), "args", json!({ "columns": { "n": [7], "m": [8] } })),
        set(set(join, "args", json!({ "on": "gone" })), "enabled", json!(false)),
        set(set(panics, "args", json!({ "during": "plan" })), "enabled", json!(false)),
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
fn a_writer_that_is_not_enabled_writes_nothing_and_clashes_with_no_one() -> Result {
    let save = |id: &str| {
        let save = node(id, "save_csv", json!(["rows/frame"]));
        set(save, "args", json!({ "path": "out.csv" }))
    };
    let pipeline = checked(json!({ "nodes": [
        rows("rows"),
        save("on"),
        set(save("off"), "enabled", json!(false)),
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
    assert_eq!(writes, ["on"]);
    for id in ["on", "off"] {
        assert_eq!(state(&pipeline, id), Some(&State::Sound), "{id}");
    }
    Ok(())
}
