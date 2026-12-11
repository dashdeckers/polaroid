//! The graph: each wire against the ports of the node it reads, and a block that is not known.

mod order;

use polaroid_core::Stage;
use serde_json::{Result, json};

use super::{args_fault, checked, fault, graph, node, order, reads, set};

#[test]
fn a_node_with_more_wires_than_its_block_has_inputs_is_faulty() -> Result<()> {
    let pipeline = checked(json!({ "nodes": [
        node("a", "scan", json!([])),
        node("many", "filter", json!(["a/frame", null])),
    ] }))?;
    assert_eq!(
        fault(&pipeline, "many"),
        graph("`filter` takes 1 input, and 2 are given")
    );
    Ok(())
}

#[test]
fn a_wire_to_a_node_or_output_not_there_is_a_fault_of_its_reader() -> Result<()> {
    let pipeline = checked(json!({ "nodes": [
        node("a", "scan", json!([])),
        node("nowhere", "filter", json!(["gone/frame"])),
        node("no_output", "filter", json!(["a/kept"])),
        node("s", "split", json!(["a/frame"])),
        node("kept", "filter", json!(["s/kept"])),
    ] }))?;
    assert_eq!(
        fault(&pipeline, "nowhere"),
        graph("reads 'gone/frame', and there is no node 'gone'")
    );
    assert_eq!(
        fault(&pipeline, "no_output"),
        graph("reads 'a/kept', and `scan` gives no output 'kept'")
    );
    assert_eq!(fault(&pipeline, "kept"), None);
    Ok(())
}

#[test]
fn a_node_of_an_unknown_block_is_faulty_and_the_rest_is_checked() -> Result<()> {
    let pipeline = checked(json!({
        "nodes": [
            node("unknown", "nothing", json!([])),
            node("expression", "is_long", json!([])),
            node("value", "top", json!([])),
            node("after", "filter", json!(["unknown/frame"])),
            node("many", "filter", json!(["unknown/frame", "unknown/frame"])),
        ],
        "expressions": { "is_long": { "Column": "km" } },
        "values": { "top": 10 },
    }))?;
    let args = |why: &str| Some((Stage::Args, format!("no block or group is called {why}")));
    assert_eq!(fault(&pipeline, "unknown"), args("`nothing`"));
    assert_eq!(
        fault(&pipeline, "expression"),
        args("`is_long`: it is an expression")
    );
    assert_eq!(fault(&pipeline, "value"), args("`top`: it is a value"));
    // a frame of an unknown block is not judged, and its reader is faulty in turn
    assert_eq!(
        fault(&pipeline, "after"),
        graph("reads 'unknown/frame', which is faulty")
    );
    assert_eq!(
        fault(&pipeline, "many"),
        graph("`filter` takes 1 input, and 2 are given")
    );
    Ok(())
}

#[test]
fn a_node_whose_block_is_neither_a_block_nor_a_group_is_faulty_and_keeps_its_wire_and_its_place()
-> Result<()> {
    let pipeline = checked(json!({ "nodes": [
        node("a", "scan", json!([])),
        node("gone", "removed", json!(["a/frame"])),
        node("b", "scan", json!([])),
    ] }))?;
    assert_eq!(reads(&pipeline, "gone"), [Some("a/frame".to_owned())]);
    assert_eq!(order(&pipeline), "a gone b");
    let why = "no block or group is called `removed`";
    assert_eq!(
        fault(&pipeline, "gone"),
        Some((Stage::Args, why.to_owned()))
    );
    Ok(())
}

#[test]
fn a_wire_to_an_output_that_a_use_does_not_give_is_faulty_unless_the_use_is() -> Result<()> {
    let pipeline = checked(json!({
        "nodes": [
            node("open", "export", json!([])),
            node("kept", "filter", json!(["open/kept"])),
            node("l", "twice", json!([])),
            node("u", "half", json!([])),
            node("x", "filter", json!(["u/x"])),
        ],
        "groups": {
            "export": { "nodes": [
                node("rows", "input", json!([])),
                node("written", "output", json!(["rows/frame"])),
            ] },
            "twice": { "nodes": [
                node("again", "twice", json!([])),
                node("written", "output", json!(["again/written"])),
            ] },
            "half": { "nodes": [
                set(node("s", "scan", json!([])), "args", json!({ "path": { "$arg": "path" } })),
                node("written", "output", json!(["s/frame"])),
            ] },
        },
    }))?;
    assert_eq!(fault(&pipeline, "kept"), graph("`open` gives no `kept`"));
    // `l/again` closes a circle, so it is faulty, and its readers are faulty in turn
    assert_eq!(
        reads(&pipeline, "l/written"),
        [Some(
            "l/again/written".to_owned()
        )]
    );
    assert_eq!(
        fault(&pipeline, "l/written"),
        graph("reads 'l/again/written', which is faulty")
    );
    // `u` is refused for the hole it does not give, so a wire to it is not judged
    let lacks = args_fault("`half` takes `path`, which is not given");
    assert_eq!(fault(&pipeline, "u"), lacks);
    assert_eq!(fault(&pipeline, "x"), graph("reads 'u/x', which is faulty"));
    Ok(())
}
