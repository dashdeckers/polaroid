//! Checking a document: the helpers that the tests of each step share, and the pipeline as a whole.

mod file;
mod graph;
mod unfold;

use polaroid_core::{Document, NodeId, Pipeline, Stage, check};
use polars::VERSION;
use serde_json::{Result, Value, json};

use crate::blocks::registry;

/// Reads `fields` as a file, for this version of Polars and with no outputs unless they are given.
fn document(mut fields: Value) -> Result<Document> {
    for (key, default) in [
        ("polars", json!(VERSION)),
        ("outputs", json!([])),
    ] {
        if fields
            .get(key)
            .is_none()
        {
            fields[key] = default;
        }
    }
    serde_json::from_value(fields)
}

/// Returns the pipeline that `check` makes of `fields` with the tests' blocks.
fn checked(fields: Value) -> Result<Pipeline> {
    Ok(check(&document(fields)?, &registry()))
}

/// Returns a node `id` of `block` that reads `inputs`.
fn node(
    id: &str,
    block: &str,
    inputs: Value,
) -> Value {
    json!({ "id": id, "block": block, "inputs": inputs })
}

/// Returns the stage and the reason of the fault of the node `id`; the fault names it and no arg.
fn fault(
    pipeline: &Pipeline,
    id: &str,
) -> Option<(Stage, String)> {
    let fault = pipeline
        .node(&id.into())?
        .fault
        .clone()?;
    assert_eq!((fault.node, fault.at), (Some(id.into()), None));
    Some((fault.stage, fault.why))
}

/// Returns a fault at stage `Graph` with the reason `why`.
fn graph(why: &str) -> Option<(Stage, String)> {
    Some((Stage::Graph, why.to_owned()))
}

/// Returns the frame that each input of the node `id` reads, as text.
fn reads(
    pipeline: &Pipeline,
    id: &str,
) -> Vec<Option<String>> {
    pipeline
        .node(&id.into())
        .into_iter()
        .flat_map(|node| &node.inputs)
        .map(|wire| {
            wire.as_ref()
                .map(ToString::to_string)
        })
        .collect()
}

/// Returns the order of the pipeline as one text, the paths apart by spaces.
fn order(pipeline: &Pipeline) -> String {
    let paths: Vec<&str> = pipeline
        .order()
        .iter()
        .map(NodeId::as_str)
        .collect();
    paths.join(" ")
}

/// Returns each fault of the pipeline as it prints.
fn faults(pipeline: &Pipeline) -> Vec<String> {
    pipeline
        .faults()
        .map(ToString::to_string)
        .collect()
}

#[test]
fn the_same_document_gives_the_same_pipeline() -> Result<()> {
    let file = json!({
        "nodes": [
            node("x", "filter", json!(["y/frame"])),
            node("y", "filter", json!(["x/frame"])),
            node("use", "pair", json!(["gone/frame"])),
        ],
        "groups": { "pair": { "nodes": [node("again", "pair", json!([]))] } },
    });
    assert_eq!(checked(file.clone())?, checked(file)?);
    Ok(())
}

#[test]
fn the_faults_of_the_nodes_come_in_the_order_of_the_graph() -> Result<()> {
    let pipeline = checked(json!({ "nodes": [
        node("late", "filter", json!(["early/frame", "early/frame"])),
        node("early", "nothing", json!([])),
    ] }))?;
    assert_eq!(
        faults(&pipeline),
        [
            "early: no block or group is called `nothing`",
            "late: `filter` takes 1 input, and 2 are given",
        ]
    );
    Ok(())
}

#[test]
fn a_node_has_the_first_of_its_faults_by_the_order_of_precedence() -> Result<()> {
    let pipeline = checked(json!({ "nodes": [
        // unfolding comes before the node alone
        node("both", "nothing", json!(["x/y/frame"])),
        // the node alone comes before the graph
        node("x", "nothing", json!(["y/frame"])),
        node("y", "filter", json!(["x/frame"])),
        // in the graph, a loop comes first, then too many wires
        node("p", "filter", json!(["q/frame", "q/frame"])),
        node("q", "filter", json!(["p/frame"])),
        node("many", "filter", json!(["gone/frame", "gone/frame"])),
    ] }))?;
    assert_eq!(
        faults(&pipeline),
        [
            "both: reads 'x/y/frame', and there is no node 'x/y'",
            "many: `filter` takes 1 input, and 2 are given",
            "x: no block or group is called `nothing`",
            "y: `y` is on a loop",
            "p: `p` is on a loop",
            "q: `q` is on a loop",
        ]
    );
    Ok(())
}
