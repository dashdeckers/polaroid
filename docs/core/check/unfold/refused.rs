//! What unfolding refuses: a circle of groups, too many wires, a wire into an `input` node.

use polaroid_core::Stage;
use serde_json::{Result, json};

use crate::check::{checked, fault, graph, node, order, reads};

#[test]
fn the_use_that_closes_a_circle_of_groups_is_faulty() -> Result<()> {
    let pipeline = checked(json!({
        "nodes": [
            node("top", "export", json!([])),
            node("me", "itself", json!([])),
        ],
        "groups": {
            "export": { "nodes": [node("i", "inner", json!([]))] },
            "inner": { "nodes": [
                node("reader", "filter", json!(["e/written"])),
                node("e", "export", json!([])),
            ] },
            "itself": { "nodes": [node("again", "itself", json!([]))] },
        },
    }))?;
    // nothing is put under the use that closes the circle; a wire to it stays
    assert_eq!(
        order(&pipeline),
        "top top/i top/i/e top/i/reader me me/again"
    );
    assert_eq!(
        reads(&pipeline, "top/i/reader"),
        [Some(
            "top/i/e/written".to_owned()
        )]
    );
    assert_eq!(
        fault(&pipeline, "top/i/e"),
        graph("`export` uses `inner`, which uses `export`")
    );
    assert_eq!(
        fault(&pipeline, "me/again"),
        graph("`itself` uses `itself`")
    );
    // the use above it is faulty at its args, since the holes of its group cannot be told
    let why = "`export`: `inner`: `export` uses `inner`, which uses `export`";
    assert_eq!(fault(&pipeline, "top"), Some((Stage::Args, why.to_owned())));
    Ok(())
}

#[test]
fn a_use_with_more_wires_than_input_nodes_is_faulty_and_unfolded() -> Result<()> {
    let pipeline = checked(json!({
        "nodes": [
            node("a", "scan", json!([])),
            node("left", "export", json!(["a/frame", null])),
        ],
        "groups": { "export": { "nodes": [
            node("rows", "input", json!([])),
            node("again", "export", json!(["rows/frame", "rows/frame"])),
        ] } },
    }))?;
    // a `null` counts, as for any node
    let count = graph("`export` takes 1 input, and 2 are given");
    assert_eq!(fault(&pipeline, "left"), count);
    assert_eq!(reads(&pipeline, "left/rows"), [Some("a/frame".to_owned())]);
    // the count is found before the circle
    assert_eq!(fault(&pipeline, "left/again"), count);
    Ok(())
}

#[test]
fn a_wire_the_file_gives_an_input_node_is_a_fault_and_is_dropped() -> Result<()> {
    let pipeline = checked(json!({
        "nodes": [
            node("a", "scan", json!([])),
            node("one", "taking", json!(["a/frame"])),
            node("free", "input", json!(["a/frame", "a/frame"])),
        ],
        "groups": { "taking": { "nodes": [
            node("wired", "input", json!(["x/frame"])),
            node("open", "input", json!([null])),
        ] } },
    }))?;
    assert_eq!(
        fault(&pipeline, "one/wired"),
        graph("an `input` is wired by its use, and 1 wire is given")
    );
    // it reads the wire of its use all the same
    assert_eq!(reads(&pipeline, "one/wired"), [Some("a/frame".to_owned())]);
    assert_eq!(
        fault(&pipeline, "free"),
        graph("an `input` is wired by its use, and 2 wires are given")
    );
    // `null` is no wire
    assert_eq!(fault(&pipeline, "one/open"), None);
    Ok(())
}

#[test]
fn a_wire_whose_node_has_a_slash_names_no_node() -> Result<()> {
    let pipeline = checked(json!({
        "nodes": [
            node("a", "scan", json!([])),
            node("left", "export", json!(["a/frame"])),
            node("top", "filter", json!(["left/written/frame"])),
            node("fed", "export", json!(["left/written/frame"])),
        ],
        "groups": { "export": { "nodes": [
            node("rows", "input", json!([])),
            node("written", "output", json!(["rows/frame"])),
            node("inside", "filter", json!(["x/y/frame"])),
        ] } },
    }))?;
    let nowhere =
        |wire: &str, node: &str| graph(&format!("reads '{wire}', and there is no node '{node}'"));
    // a path of the pipeline, written in the file, is no wire
    assert_eq!(
        fault(&pipeline, "top"),
        nowhere("left/written/frame", "left/written")
    );
    // inside a group it is not put under the path
    assert_eq!(fault(&pipeline, "left/inside"), nowhere("x/y/frame", "x/y"));
    // on a use, the `input` node that reads the wire is the reader
    assert_eq!(fault(&pipeline, "fed"), None);
    assert_eq!(
        fault(&pipeline, "fed/rows"),
        nowhere("left/written/frame", "left/written")
    );
    Ok(())
}

#[test]
fn a_mistake_in_a_group_shows_once_for_each_use_by_path() -> Result<()> {
    let pipeline = checked(json!({
        "nodes": [
            node("a", "scan", json!([])),
            node("left", "export", json!(["a/frame"])),
            node("right", "export", json!(["a/frame"])),
        ],
        "groups": { "export": { "nodes": [
            node("rows", "input", json!([])),
            node("lost", "filter", json!(["x/frame"])),
        ] } },
    }))?;
    for path in ["left", "right"] {
        let why = format!("reads '{path}/x/frame', and there is no node '{path}/x'");
        assert_eq!(fault(&pipeline, &format!("{path}/lost")), graph(&why));
        // a fault under a use is no fault of the use
        assert_eq!(fault(&pipeline, path), None);
    }
    Ok(())
}

#[test]
fn the_nodes_under_a_faulty_use_are_still_checked() -> Result<()> {
    let pipeline = checked(json!({
        "nodes": [
            node("a", "scan", json!([])),
            node("left", "export", json!(["a/frame", "a/frame"])),
        ],
        "groups": { "export": { "nodes": [
            node("rows", "input", json!([])),
            node("keep", "filter", json!(["rows/frame", "rows/frame"])),
        ] } },
    }))?;
    let count = |block: &str| graph(&format!("`{block}` takes 1 input, and 2 are given"));
    assert_eq!(fault(&pipeline, "left"), count("export"));
    assert_eq!(fault(&pipeline, "left/rows"), None);
    assert_eq!(fault(&pipeline, "left/keep"), count("filter"));
    Ok(())
}
