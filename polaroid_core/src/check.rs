//! `check`: a document and a registry in, a `Pipeline` out, its steps run in order.

mod file;
mod flat;
mod graph;
mod path;
mod read;
mod sound;
mod targets;
mod unfold;
mod why;

use serde_json::Value;

use self::flat::{Flat, Found, Kind};
use crate::document::Document;
use crate::fault::Fault;
use crate::pipeline::{Checked, Pipeline};
use crate::registry::Registry;

/// Returns the pipeline of `document`, with a fault for each thing that is wrong.
pub fn check(
    document: &Document,
    registry: &Registry,
) -> Pipeline {
    if let Some(fault) = file::refused(document, registry) {
        return Pipeline {
            refused: Some(fault),
            ..Pipeline::default()
        };
    }
    let unfolded = unfold::unfold(document);
    let read = read::read(&unfolded.nodes, document, registry);
    let alone = [&unfolded.faults, &read.faults];
    let graph = graph::graph(&unfolded.nodes, &alone, document, registry);
    let mut precedence = vec![
        &unfolded.faults,
        &graph.unknown,
        &read.faults,
        &graph.wires,
    ];
    let sound = sound::sound(&graph, &precedence);
    let clashes = targets::clashes(&unfolded.nodes, &read.nodes, &sound);
    precedence.push(&clashes);
    let order = graph
        .order
        .iter()
        .filter_map(|at| {
            unfolded
                .nodes
                .get(*at)
        })
        .map(|node| node.id.clone())
        .collect();
    let mut pipeline = Pipeline {
        order,
        outputs: unfolded.outputs,
        holes: read.holes,
        ..Pipeline::default()
    };
    for ((at, node), typed) in unfolded
        .nodes
        .iter()
        .enumerate()
        .zip(read.nodes)
    {
        let checked = checked(at, node, typed.args, &precedence);
        if let (None, Some(block)) = (&checked.fault, typed.block) {
            pipeline
                .blocks
                .insert(node.id.clone(), block);
        }
        pipeline
            .nodes
            .insert(node.id.clone(), checked);
    }
    pipeline
}

/// Makes the node at place `at` of the pipeline, with its args and its first fault by `precedence`.
fn checked(
    at: usize,
    node: &Flat,
    args: Option<Value>,
    precedence: &[&Found],
) -> Checked {
    let fault = precedence
        .iter()
        .find_map(|found| found.get(&at))
        .map(|fault| Fault {
            node: Some(node.id.clone()),
            ..fault.clone()
        });
    Checked {
        block: node
            .stored
            .block
            .clone(),
        is_use: matches!(node.kind, Kind::Use(..)),
        inputs: node
            .inputs
            .iter()
            .map(|wire| {
                wire.as_ref()
                    .map(|wire| wire.frame().clone())
            })
            .collect(),
        args,
        fault,
    }
}
