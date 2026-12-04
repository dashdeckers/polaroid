//! The ports of a card: how many inputs its node has, and the names of its outputs.

use indexmap::IndexSet;
use polaroid_core::{Document, Node};
use polaroid_work::Known;

/// Returns how many inputs `node` has and its outputs: its block's, or those of its group.
pub(super) fn ports(
    node: &Node,
    document: &Document,
    known: Option<&Known>,
) -> (usize, Vec<String>) {
    let block = node.block.as_str();
    let offer = known.and_then(|known| {
        known
            .blocks
            .get(block)
    });
    let group = document
        .groups
        .get(block)
        .or_else(|| {
            known?
                .groups
                .get(block)
        });
    let ends = |end: &'static str| {
        group
            .into_iter()
            .flat_map(|group| &group.nodes)
            .filter(move |node| node.block == end)
    };
    let (inputs, outputs) = match offer {
        Some(offer) => (
            offer.inputs.len(),
            offer
                .outputs
                .clone(),
        ),
        None if group.is_some() => (
            ends("input").count(),
            ends("output")
                .map(|end| end.id.to_string())
                .collect(),
        ),
        // what is not known has the outputs that are read of it
        None => (0, read(node, &document.nodes)),
    };
    let wired = node.inputs.len();
    (inputs.max(wired), outputs)
}

/// Returns the outputs of `node` that `nodes` read, each once, in the order they are first read.
fn read(
    node: &Node,
    nodes: &[Node],
) -> Vec<String> {
    let read: IndexSet<&String> = nodes
        .iter()
        .flat_map(|reader| &reader.inputs)
        .flatten()
        .filter(|frame| frame.node == node.id)
        .map(|frame| &frame.output)
        .collect();
    read.into_iter()
        .cloned()
        .collect()
}
