//! Kept frames: the rows a caller holds, read in place of the plans above them, and their levels.

use std::collections::HashMap;

use polaroid_core::FrameId;
use polars::prelude::{DataFrame, df};
use serde_json::{Value, json};

use super::{Result, collected_with, frame, rows};
use crate::blocks::calls;
use crate::check::{checked, node, set};

/// Returns the levels of the kept frames above `targets` in the file of `fields`, as text.
fn levels(
    fields: Value,
    targets: &[&str],
) -> serde_json::Result<Vec<Vec<String>>> {
    let targets: Vec<FrameId> = targets
        .iter()
        .map(|text| frame(text))
        .collect();
    let levels = checked(fields)?.levels(&targets);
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

#[test]
fn a_held_frame_is_read_from_its_rows_and_nothing_above_it_is_planned() -> Result {
    let top = node("top", "counts", json!(["rows/frame"]));
    let pipeline = checked(json!({ "nodes": [
        rows("rows"),
        set(top, "args", json!({ "name": "above a held frame" })),
        node("after", "filter", json!(["top/left"])),
    ] }))?;
    let held = HashMap::from([(frame("top/left"), df!("n" => [7_i64, 8])?)]);
    let asked = ["after/frame", "top/left"];
    assert_eq!(
        collected_with(&pipeline, &asked, &held),
        [Ok(vec![7, 8]), Ok(vec![7, 8])]
    );
    assert_eq!(calls("above a held frame"), [0]);
    assert_eq!(
        collected_with(&pipeline, &["top/right"], &held),
        [Ok(vec![1, 2, 3])]
    );
    assert_eq!(calls("above a held frame"), [0, 3]);
    Ok(())
}

#[test]
fn a_held_frame_that_nothing_asked_reads_is_ignored() -> Result {
    let pipeline = checked(json!({ "nodes": [rows("rows"), rows("other")] }))?;
    let held: HashMap<_, DataFrame> = HashMap::from([
        (frame("other/frame"), df!("n" => [9_i64])?),
        (frame("nope/frame"), df!("x" => ["no node"])?),
    ]);
    assert_eq!(
        collected_with(&pipeline, &["rows/frame"], &held),
        [Ok(vec![1, 2, 3])]
    );
    Ok(())
}

#[test]
fn held_rows_whose_columns_are_not_those_check_found_are_refused() -> Result {
    let two = set(
        node("rows", "rows", json!([])),
        "args",
        json!({ "columns": { "a": [1], "n": [2] } }),
    );
    let pipeline =
        checked(json!({ "nodes": [two, node("after", "filter", json!(["rows/frame"]))] }))?;
    for (rows, why) in [
        (
            df!("a" => [1_i64], "n" => [2.5])?,
            "schema dtypes differ at index 1 for column n: Float64 != Int64",
        ),
        (
            df!("n" => [2_i64], "a" => [1_i64])?,
            "schema names differ at index 0: n != a",
        ),
        (
            df!("a" => [1_i64])?,
            "schemas contained differing number of columns: 1 != 2",
        ),
    ] {
        let held = HashMap::from([(frame("rows/frame"), rows)]);
        let refused = format!("rows: the rows held for 'rows/frame' differ: {why}");
        assert_eq!(
            collected_with(&pipeline, &["after/frame", "rows/frame"], &held),
            [
                Err(refused.clone()),
                Err(refused)
            ]
        );
    }
    Ok(())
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
    let file = json!({ "nodes": nodes, "collect": ["c/frame", "a/frame", "b/frame"] });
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
    let file = json!({ "nodes": nodes, "collect": ["a/frame", "b/frame"] });
    assert_eq!(levels(file, &["j/frame"])?, [["a/frame", "b/frame"]]);
    Ok(())
}

#[test]
fn a_kept_frame_above_no_target_is_in_no_level() -> Result {
    let nodes = [
        rows("rows"),
        filter("a", "rows/frame"),
        filter("b", "rows/frame"),
    ];
    let file = json!({ "nodes": nodes, "collect": ["a/frame"] });
    assert_eq!(levels(file, &["b/frame"])?, Vec::<Vec<String>>::new());
    Ok(())
}

#[test]
fn a_kept_output_that_nothing_reads_is_in_no_level_though_its_node_is_above() -> Result {
    let nodes = [
        rows("rows"),
        node("s", "split", json!(["rows/frame"])),
        filter("after", "s/kept"),
    ];
    let file = json!({ "nodes": nodes, "collect": ["s/dropped"] });
    assert_eq!(levels(file, &["after/frame"])?, Vec::<Vec<String>>::new());
    Ok(())
}

#[test]
fn a_kept_frame_that_is_a_target_is_in_a_level() -> Result {
    let file =
        json!({ "nodes": [rows("rows"), filter("a", "rows/frame")], "collect": ["a/frame"] });
    assert_eq!(levels(file, &["a/frame"])?, [["a/frame"]]);
    Ok(())
}

#[test]
fn a_kept_frame_given_by_a_use_is_the_frame_of_its_output_node() -> Result {
    let export = json!({ "nodes": [
        node("rows", "input", json!([])),
        filter("keep", "rows/frame"),
        node("written", "output", json!(["keep/frame"])),
    ] });
    let file = json!({
        "nodes": [rows("rows"), node("left", "export", json!(["rows/frame"])), filter("top", "left/written")],
        "collect": ["left/written"],
        "groups": { "export": export },
    });
    assert_eq!(levels(file, &["top/frame"])?, [["left/written/frame"]]);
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
    let file = json!({ "nodes": nodes, "collect": ["q/frame", "p/frame", "x/frame"] });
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
    let file = json!({ "nodes": nodes, "collect": ["b/frame", "side/frame", "a/frame"] });
    assert_eq!(
        levels(file, &["j/frame"])?,
        [
            vec!["a/frame", "side/frame"],
            vec!["b/frame"]
        ]
    );
    Ok(())
}
