//! The wires and the kept frames that follow a node renamed or removed, in its list and at cards.

use std::iter::once;
use std::mem;

use polaroid_core::{Document, FrameId, Name, Node, NodeId};

use crate::file::lists;
use crate::place::List;

/// Leads what read the frames of `node`, which stood in `list`, to the id `to`; with none, what
/// read its `frame` to the one frame the node read, if it read one alone, and the rest to nothing.
pub(super) fn follow(
    document: &mut Document,
    list: &List,
    node: &Node,
    to: Option<&NodeId>,
) {
    let has_twin = list
        .nodes_mut(document)
        .is_ok_and(|nodes| {
            nodes
                .iter()
                .any(|other| other.id == node.id)
        });
    if has_twin {
        return;
    }
    // a removed step of one input hands on what it read, as one that is not enabled does
    if let (None, [Some(read)]) = (to, &node.inputs[..]) {
        let own = FrameId::new(node.id.clone(), "frame");
        let inputs = list
            .nodes_mut(document)
            .into_iter()
            .flatten()
            .flat_map(|node| &mut node.inputs)
            .flatten();
        for input in inputs.filter(|input| **input == own) {
            *input = read.clone();
        }
    }
    led(document, list, |frame| {
        (frame.node == node.id).then(|| to.map(|to| FrameId::new(to.clone(), &frame.output)))
    });
    let (List::Group(group), "output") = (list, node.block.as_str()) else {
        return;
    };
    let lists: Vec<List> = lists(document)
        .map(|(list, _)| list)
        .collect();
    for list in lists {
        let cards: Vec<NodeId> = list
            .nodes_mut(document)
            .into_iter()
            .flatten()
            .filter(|card| card.block == group.as_str())
            .map(|card| card.id.clone())
            .collect();
        led(document, &list, |frame| {
            let is_output = cards.contains(&frame.node) && frame.output == node.id.as_str();
            is_output.then(|| to.map(|to| FrameId::new(frame.node.clone(), to.as_str())))
        });
    }
}

/// Leads each wire of `list`, and each kept frame if it is the file's, where `turned` says.
pub(super) fn led(
    document: &mut Document,
    list: &List,
    turned: impl Fn(&FrameId) -> Option<Option<FrameId>>,
) {
    if *list == List::File {
        document.keep = mem::take(&mut document.keep)
            .into_iter()
            .filter_map(|frame| turned(&frame).unwrap_or(Some(frame)))
            .collect();
    }
    for node in list
        .nodes_mut(document)
        .into_iter()
        .flatten()
    {
        let before = node.inputs.clone();
        for input in &mut node.inputs {
            if let Some(to) = input
                .as_ref()
                .and_then(&turned)
            {
                *input = to;
            }
        }
        if node.inputs != before {
            trim(&mut node.inputs);
        }
    }
}

/// Takes the input `input` out of every card of the group `group`, the later inputs moving up.
pub(super) fn unplug(
    document: &mut Document,
    group: &Name,
    input: usize,
) {
    let groups = document
        .groups
        .values_mut()
        .map(|group| &mut group.nodes);
    let cards = once(&mut document.nodes)
        .chain(groups)
        .flatten()
        .filter(|card| card.block == group.as_str());
    for card in cards {
        if input < card.inputs.len() {
            card.inputs
                .remove(input);
            trim(&mut card.inputs);
        }
    }
}

/// Takes the nulls off the end of `inputs`, so that a node that reads nothing writes none.
pub(crate) fn trim(inputs: &mut Vec<Option<FrameId>>) {
    while let Some(None) = inputs.last() {
        inputs.pop();
    }
}

/// Checks whether `node` is a port of a group: an `input` or an `output`.
pub(crate) fn is_port(node: &Node) -> bool {
    matches!(node.block.as_str(), "input" | "output")
}
