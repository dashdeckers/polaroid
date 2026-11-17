//! Checking a document: the helpers that the tests of each step share, and the pipeline as a whole.

mod columns;
mod directory;
mod file;
mod graph;
mod plugins;
mod precedence;
mod read;
mod targets;
mod unfold;

use std::path::Path;

use polaroid_core::{Document, Fault, Kernels, NodeId, Pipeline, Stage, State, check};
use polars::VERSION;
use serde_json::{Result, Value, json};

use crate::blocks::registry;

/// Reads `fields` as a file, for this version of Polars and with no outputs unless they are given.
pub(crate) fn document(mut fields: Value) -> Result<Document> {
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
pub(crate) fn checked(fields: Value) -> Result<Pipeline> {
    Ok(check(
        &document(fields)?,
        &registry(),
        &Kernels::default(),
        Path::new(""),
    ))
}

/// Returns a node `id` of `block` that reads `inputs`, with args that its block reads.
pub(crate) fn node(
    id: &str,
    block: &str,
    inputs: Value,
) -> Value {
    let n = json!({ "BinaryExpr": {
        "left": { "Column": "n" }, "op": "Gt", "right": { "Literal": { "Dyn": { "Int": 0 } } },
    } });
    let args = match block {
        "scan" => json!({ "path": "in.csv" }),
        "filter" => json!({ "predicates": [n] }),
        "join" => json!({ "on": "n" }),
        "split" => json!({ "predicate": n }),
        "rows" => json!({ "columns": {} }),
        _ => json!({}),
    };
    json!({ "id": id, "block": block, "inputs": inputs, "args": args })
}

/// Returns `node` with `field`, such as `args` or `with`, set to `value`.
pub(crate) fn set(
    mut node: Value,
    field: &str,
    value: Value,
) -> Value {
    node[field] = value;
    node
}

/// Returns the args of the node `id`, with every name resolved.
pub(crate) fn args(
    pipeline: &Pipeline,
    id: &str,
) -> Option<Value> {
    pipeline
        .node(&id.into())?
        .args
        .clone()
}

/// Returns the fault of the node `id` if it is faulty.
fn faulty(
    pipeline: &Pipeline,
    id: &str,
) -> Option<Fault> {
    match &pipeline
        .node(&id.into())?
        .state
    {
        State::Faulty(fault) => Some(fault.clone()),
        _ => None,
    }
}

/// Returns the stage, the arg and the reason of the fault of the node `id`, which names it.
pub(crate) fn fault_at(
    pipeline: &Pipeline,
    id: &str,
) -> Option<(Stage, Option<String>, String)> {
    let fault = faulty(pipeline, id)?;
    assert_eq!(fault.node, Some(id.into()));
    let at = fault.at.map(|at| {
        at.as_str()
            .to_owned()
    });
    Some((fault.stage, at, fault.why))
}

/// Returns the stage and the reason of the fault of the node `id`; the fault names it and no arg.
fn fault(
    pipeline: &Pipeline,
    id: &str,
) -> Option<(Stage, String)> {
    let fault = faulty(pipeline, id)?;
    assert_eq!((fault.node, fault.at), (Some(id.into()), None));
    Some((fault.stage, fault.why))
}

/// Returns a fault at stage `Args` with the reason `why`.
fn args_fault(why: &str) -> Option<(Stage, String)> {
    Some((Stage::Args, why.to_owned()))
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
