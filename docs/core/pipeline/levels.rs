//! The levels of kept frames: the order in which a caller collects them.

use std::collections::HashMap;

use polaroid_core::FrameId;
use polars::prelude::DataFrame;
use serde_json::{Value, json};

use super::{Result, frame, rows};
use crate::check::{checked, node, set};

/// Returns the levels of the kept frames above `frames` in the file of `fields`, as text.
fn levels(
    fields: Value,
    frames: &[&str],
) -> serde_json::Result<Vec<Vec<String>>> {
    levels_from(fields, frames, &[])
}

/// Returns the levels as `levels` does, with rows given for each frame of `kept`.
fn levels_from(
    fields: Value,
    frames: &[&str],
    kept: &[&str],
) -> serde_json::Result<Vec<Vec<String>>> {
    let frames: Vec<FrameId> = frames
        .iter()
        .map(|text| frame(text))
        .collect();
    let kept: HashMap<FrameId, DataFrame> = kept
        .iter()
        .map(|text| (frame(text), DataFrame::empty()))
        .collect();
    let levels = checked(fields)?.levels(&frames, &kept);
    Ok(levels
        .iter()
        .map(|level| {
            level
                .iter()
                .map(ToString::to_string)
                .collect()
        })
        .collect())
}

/// Returns a filter `id` that reads `input`.
fn filter(
    id: &str,
    input: &str,
) -> Value {
    node(id, "filter", json!([input]))
}

/// Returns a file with a use `left` of the group `export`, its output `written` kept and read.
fn export() -> Value {
    let export = json!({ "nodes": [
        node("rows", "input", json!([])),
        filter("keep", "rows/frame"),
        node("written", "output", json!(["keep/frame"])),
    ] });
    json!({
        "nodes": [
            rows("rows"),
            node("left", "export", json!(["rows/frame"])),
            filter("top", "left/written"),
        ],
        "keep": ["left/written"],
        "groups": { "export": export },
    })
}

#[test]
fn a_chain_of_three_kept_frames_is_three_levels() -> Result {
    let nodes = [
        rows("rows"),
        filter("a", "rows/frame"),
        filter("b", "a/frame"),
        filter("c", "b/frame"),
        filter("d", "c/frame"),
    ];
    let file = json!({ "nodes": nodes, "keep": ["c/frame", "a/frame", "b/frame"] });
    assert_eq!(
        levels(file, &["d/frame"])?,
        [
            ["a/frame"],
            ["b/frame"],
            ["c/frame"]
        ]
    );
    Ok(())
}

#[test]
fn two_kept_frames_side_by_side_are_one_level() -> Result {
    let nodes = [
        rows("rows"),
        filter("a", "rows/frame"),
        filter("b", "rows/frame"),
        node("j", "join", json!(["a/frame", "b/frame"])),
    ];
    let file = json!({ "nodes": nodes, "keep": ["a/frame", "b/frame"] });
    assert_eq!(levels(file, &["j/frame"])?, [["a/frame", "b/frame"]]);
    Ok(())
}

#[test]
fn a_kept_frame_above_no_frame_asked_is_in_no_level() -> Result {
    let nodes = [
        rows("rows"),
        filter("a", "rows/frame"),
        filter("b", "rows/frame"),
    ];
    let file = json!({ "nodes": nodes, "keep": ["a/frame"] });
    assert_eq!(levels(file, &["b/frame"])?, Vec::<Vec<String>>::new());
    Ok(())
}

#[test]
fn a_kept_output_that_nothing_reads_is_in_no_level_though_its_node_is_above() -> Result {
    let counts = node("c", "counts", json!(["rows/frame"]));
    let nodes = [
        rows("rows"),
        set(
            counts,
            "args",
            json!({ "name": "a node with an output kept and unread" }),
        ),
        filter("after", "c/left"),
    ];
    let file = json!({ "nodes": nodes, "keep": ["c/right"] });
    assert_eq!(levels(file, &["after/frame"])?, Vec::<Vec<String>>::new());
    Ok(())
}

#[test]
fn a_kept_frame_that_is_asked_is_in_a_level() -> Result {
    let file = json!({ "nodes": [rows("rows"), filter("a", "rows/frame")], "keep": ["a/frame"] });
    assert_eq!(levels(file, &["a/frame"])?, [["a/frame"]]);
    Ok(())
}

#[test]
fn a_kept_frame_given_by_a_use_is_the_frame_of_its_output_node() -> Result {
    assert_eq!(levels(export(), &["top/frame"])?, [["left/written/frame"]]);
    Ok(())
}

#[test]
fn an_output_of_a_use_asked_by_its_name_is_led_as_plans_with_leads_it() -> Result {
    assert_eq!(
        levels(export(), &["left/written"])?,
        [["left/written/frame"]]
    );
    Ok(())
}

#[test]
fn a_frame_read_by_two_kept_frames_on_different_levels_comes_before_both() -> Result {
    let nodes = [
        rows("rows"),
        filter("x", "rows/frame"),
        filter("p", "x/frame"),
        node("q", "join", json!(["x/frame", "p/frame"])),
    ];
    let file = json!({ "nodes": nodes, "keep": ["q/frame", "p/frame", "x/frame"] });
    assert_eq!(
        levels(file, &["q/frame"])?,
        [
            ["x/frame"],
            ["p/frame"],
            ["q/frame"]
        ]
    );
    Ok(())
}

#[test]
fn a_node_that_is_not_enabled_reads_all_its_wires_as_it_does_for_plans() -> Result {
    let off = |node: Value| set(node, "enabled", json!(false));
    let nodes = [
        rows("rows"),
        filter("a", "rows/frame"),
        off(filter("b", "a/frame")),
        filter("side", "rows/frame"),
        off(node("j", "join", json!(["b/frame", "side/frame"]))),
    ];
    let file = json!({ "nodes": nodes, "keep": ["b/frame", "side/frame", "a/frame"] });
    assert_eq!(
        levels(file, &["j/frame"])?,
        [
            vec!["a/frame", "side/frame"],
            vec!["b/frame"]
        ]
    );
    Ok(())
}

#[test]
fn a_kept_frame_given_as_rows_and_those_read_only_through_it_are_in_no_level() -> Result {
    let nodes = [
        rows("rows"),
        filter("a", "rows/frame"),
        filter("b", "a/frame"),
        filter("c", "b/frame"),
        filter("d", "c/frame"),
    ];
    let file = json!({ "nodes": nodes, "keep": ["a/frame", "b/frame", "c/frame"] });
    assert_eq!(
        levels_from(file.clone(), &["d/frame"], &["b/frame"])?,
        [["c/frame"]]
    );
    assert_eq!(
        levels_from(file, &["b/frame"], &["b/frame"])?,
        Vec::<Vec<String>>::new()
    );
    Ok(())
}

#[test]
fn a_kept_frame_read_past_the_rows_given_is_still_in_a_level() -> Result {
    let nodes = [
        rows("rows"),
        filter("a", "rows/frame"),
        filter("b", "a/frame"),
        node("d", "join", json!(["a/frame", "b/frame"])),
    ];
    let file = json!({ "nodes": nodes, "keep": ["a/frame", "b/frame"] });
    assert_eq!(
        levels_from(file, &["d/frame"], &["b/frame"])?,
        [["a/frame"]]
    );
    Ok(())
}

#[test]
fn a_kept_frame_below_rows_given_is_collected_as_early_as_one_below_nothing_kept() -> Result {
    let nodes = [
        rows("rows"),
        filter("a", "rows/frame"),
        filter("b", "a/frame"),
        filter("side", "rows/frame"),
        node("j", "join", json!(["b/frame", "side/frame"])),
    ];
    let file = json!({ "nodes": nodes, "keep": ["a/frame", "b/frame", "side/frame"] });
    assert_eq!(
        levels_from(file, &["j/frame"], &["a/frame"])?,
        [["b/frame", "side/frame"]]
    );
    Ok(())
}
