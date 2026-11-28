//! The order of the nodes, and the nodes on a loop.

use serde_json::{Result, json};

use crate::check::{checked, fault, graph, node, order, reads};

#[test]
fn a_node_comes_after_what_it_reads_else_in_the_order_of_the_file() -> Result<()> {
    let pipeline = checked(json!({ "nodes": [
        node("c", "filter", json!(["b/frame"])),
        node("b", "filter", json!(["a/frame"])),
        node("a", "scan", json!([])),
        node("z", "scan", json!([])),
        node("j", "join", json!(["c/frame", "z/frame"])),
    ] }))?;
    assert_eq!(order(&pipeline), "a b c z j");
    Ok(())
}

#[test]
fn nodes_on_a_loop_or_below_one_come_last_and_a_loop_is_faulty() -> Result<()> {
    let pipeline = checked(json!({ "nodes": [
        node("b", "filter", json!(["a/frame"])),
        node("x", "filter", json!(["y/frame"])),
        node("both", "join", json!(["s/kept", "s/dropped"])),
        node("a", "scan", json!([])),
        node("below", "filter", json!(["x/frame"])),
        node("s", "split", json!(["b/frame"])),
        node("y", "filter", json!(["x/frame"])),
        node("self", "filter", json!(["self/frame"])),
        node("mixed", "join", json!(["below/frame", "both/frame"])),
    ] }))?;
    assert_eq!(order(&pipeline), "a b s both x y self below mixed");
    for id in ["x", "y", "self"] {
        assert_eq!(fault(&pipeline, id), graph(&format!("`{id}` is on a loop")));
    }
    Ok(())
}

#[test]
fn a_loop_of_three_nodes_is_found_whatever_their_order_in_the_file() -> Result<()> {
    let pipeline = checked(json!({ "nodes": [
        node("c", "filter", json!(["b/frame"])),
        node("a", "filter", json!(["c/frame"])),
        node("b", "filter", json!(["a/frame"])),
    ] }))?;
    assert_eq!(order(&pipeline), "c a b");
    for id in ["a", "b", "c"] {
        assert_eq!(fault(&pipeline, id), graph(&format!("`{id}` is on a loop")));
    }
    Ok(())
}

#[test]
fn a_wire_that_names_no_node_is_no_read_and_makes_no_loop() -> Result<()> {
    let pipeline = checked(json!({
        "nodes": [
            node("t", "filter", json!(["u/rows/frame"])),
            node("u", "pass", json!(["t/frame"])),
        ],
        "groups": { "pass": { "nodes": [
            node("rows", "input", json!([])),
            node("out", "output", json!(["rows/frame"])),
        ] } },
    }))?;
    let why = "reads 'u/rows/frame', and there is no node 'u/rows'";
    assert_eq!(fault(&pipeline, "t"), graph(why));
    // `u/rows` reads `t`, and `t` reads nothing in the pipeline
    assert_eq!(
        fault(&pipeline, "u/rows"),
        graph("reads 't/frame', which is faulty")
    );
    assert_eq!(order(&pipeline), "t u u/rows u/out");
    // so `t` reads nothing, and what is up stream of it is itself
    assert_eq!(reads(&pipeline, "t"), [None]);
    assert_eq!(
        pipeline
            .upstream(&["t".into()])
            .len(),
        1
    );
    Ok(())
}
