//! Inputs not wired: the node and what reads it are incomplete, which is no fault.

use polaroid_core::{Pipeline, Stage, State};
use serde_json::{Result, json};

use super::{file, join, keep, rows};
use crate::check::{checked, fault, faults, graph, node, set};

/// Returns the stage and the reason of the node `id` if it is incomplete; they name it and no arg.
fn incomplete(
    pipeline: &Pipeline,
    id: &str,
) -> Option<(Stage, String)> {
    let State::Incomplete(fault) = &pipeline
        .node(&id.into())?
        .state
    else {
        return None;
    };
    assert_eq!((&fault.node, &fault.at), (&Some(id.into()), &None));
    Some((fault.stage, fault.why.clone()))
}

#[test]
fn an_input_not_wired_makes_its_node_and_its_readers_incomplete_and_not_faulty() -> Result<()> {
    let pipeline = checked(file(json!([
        join("half", json!(["rows/frame", null]), "n"),
        keep("after", "half/frame", "n"),
        keep("last", "after/frame", "n"),
        node("short", "join", json!(["rows/frame"])),
    ])))?;
    assert_eq!(
        incomplete(&pipeline, "half"),
        graph("input 'right' is not wired")
    );
    for below in ["after", "last"] {
        assert_eq!(
            incomplete(&pipeline, below),
            graph("waits for 'half', whose input 'right' is not wired")
        );
    }
    assert_eq!(
        incomplete(&pipeline, "short"),
        graph("input 'right' is not wired")
    );
    assert_eq!(faults(&pipeline), Vec::<String>::new());
    Ok(())
}

#[test]
fn a_faulty_read_comes_before_an_input_that_is_not_wired() -> Result<()> {
    let pipeline = checked(file(json!([
        node("gone", "nothing", json!([])),
        join("half", json!(["gone/frame", null]), "n"),
        join("both", json!(["rows/frame", "half/frame"]), "n"),
    ])))?;
    assert_eq!(
        fault(&pipeline, "half"),
        graph("reads 'gone/frame', which is faulty")
    );
    assert_eq!(incomplete(&pipeline, "half"), None);
    assert_eq!(
        fault(&pipeline, "both"),
        graph("reads 'half/frame', which is faulty")
    );
    Ok(())
}

#[test]
fn a_fault_of_its_own_comes_before_an_input_that_is_not_wired() -> Result<()> {
    let bad = set(
        node("bad", "filter", json!([null])),
        "args",
        json!({ "predicates": [] }),
    );
    let pipeline = checked(file(json!([
        bad,
        keep("after", "bad/frame", "n")
    ])))?;
    assert_eq!(incomplete(&pipeline, "bad"), None);
    assert_eq!(
        fault(&pipeline, "after"),
        graph("reads 'bad/frame', which is faulty")
    );
    Ok(())
}

#[test]
fn an_input_node_that_its_use_does_not_wire_is_incomplete_and_so_is_what_reads_it() -> Result<()> {
    let pipeline = checked(json!({
        "nodes": [
            node("top", "input", json!([])),
            node("left", "export", json!([])),
            node("after", "filter", json!(["left/written"])),
        ],
        "groups": { "export": { "nodes": [
            node("rows", "input", json!([])),
            node("written", "output", json!(["rows/frame"])),
        ] } },
    }))?;
    assert_eq!(
        incomplete(&pipeline, "top"),
        graph("input 'frame' is not wired")
    );
    assert_eq!(
        incomplete(&pipeline, "left/rows"),
        graph("input 'frame' is not wired")
    );
    assert_eq!(
        incomplete(&pipeline, "after"),
        graph("waits for 'left/rows', whose input 'frame' is not wired")
    );
    assert_eq!(incomplete(&pipeline, "left"), None);
    Ok(())
}

#[test]
fn an_output_node_left_open_is_incomplete_and_a_sibling_that_is_read_stays_sound() -> Result<()> {
    let pipeline = checked(json!({
        "nodes": [
            rows(),
            node("pair", "two", json!(["rows/frame"])),
            node("after", "filter", json!(["pair/kept"])),
        ],
        "groups": { "two": { "nodes": [
            node("in", "input", json!([])),
            node("kept", "output", json!(["in/frame"])),
            node("open", "output", json!([])),
        ] } },
    }))?;
    assert_eq!(
        incomplete(&pipeline, "pair/open"),
        graph("input 'frame' is not wired")
    );
    for id in ["pair", "pair/kept", "after"] {
        assert_eq!(
            pipeline
                .node(&id.into())
                .map(|node| &node.state),
            Some(&State::Sound),
            "{id}"
        );
    }
    Ok(())
}
