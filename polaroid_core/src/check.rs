//! `check`: a document and a registry in, a `Pipeline` out, its steps run in order.

mod file;
mod flat;
mod graph;
mod unfold;
mod why;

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
    let graph = graph::graph(&unfolded.nodes, &unfolded.faults, document, registry);
    let precedence = [
        &unfolded.faults,
        &graph.unknown,
        &graph.wires,
    ];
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
    let nodes = unfolded
        .nodes
        .iter()
        .enumerate()
        .map(|(at, node)| (node.id.clone(), checked(at, node, &precedence)))
        .collect();
    Pipeline {
        refused: None,
        nodes,
        order,
        outputs: unfolded.outputs,
    }
}

/// Makes the node at place `at` of the pipeline, with its first fault by `precedence`.
fn checked(
    at: usize,
    node: &Flat,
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
        fault,
    }
}
