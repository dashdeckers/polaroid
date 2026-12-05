//! The ports of a card: the names of the inputs and of the outputs of its node.

use indexmap::IndexSet;
use polaroid_core::{Document, Node};
use polaroid_work::Known;

/// Returns the inputs of `node` and its outputs by name: its block's, or those of its group.
pub(super) fn ports(
    node: &Node,
    document: &Document,
    known: Option<&Known>,
) -> (Vec<String>, Vec<String>) {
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
            .map(|end| end.id.to_string())
            .collect()
    };
    let (mut inputs, outputs): (Vec<String>, Vec<String>) = match offer {
        Some(offer) => (
            offer.inputs.clone(),
            offer
                .outputs
                .clone(),
        ),
        None if group.is_some() => (ends("input"), ends("output")),
        // what is not known has the outputs that are read of it
        None => (Vec::new(), read(node, &document.nodes)),
    };
    // an input that is wired and has no name is named by its number
    let numbered = (inputs.len()..node.inputs.len()).map(|nth| nth.to_string());
    inputs.extend(numbered);
    (inputs, outputs)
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
