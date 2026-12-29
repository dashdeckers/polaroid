//! The ports of a card: the inputs and the outputs of its node, by name and as frames.

use indexmap::IndexSet;
use polaroid_core::{Document, FrameId, Node, NodeId};
use polaroid_work::Known;

use super::Given;

/// An input of a card: its name, and the frame it reads where it is wired.
#[derive(Clone, Debug, PartialEq)]
pub struct Input {
    pub name: String,
    pub reads: Option<FrameId>,
}

/// An output of a card: the frame it gives, and whether that is kept.
#[derive(Clone, Debug, PartialEq)]
pub struct Output {
    /// The frame as the nodes beside its node read it.
    pub frame: FrameId,
    /// The frame as the workers know it, by the path of its node; none in a group no card
    /// stands for.
    pub path: Option<FrameId>,
    /// Whether the file keeps it, or inside a group card, where the file cannot, the window.
    pub is_kept: bool,
}

impl Output {
    /// Returns the output `output` of the node `id`, which the workers know at `path`, kept as
    /// the file and the ticks that are `given` say.
    pub(super) fn new(
        id: &NodeId,
        path: Option<&NodeId>,
        output: String,
        given: &Given,
    ) -> Output {
        let path = path.map(|path| FrameId::new(path.clone(), &output));
        let is_kept = |path: &FrameId| {
            let keeps = given
                .document
                .keep
                .contains(path);
            let tick = given
                .keys
                .tick(given.document, given.told, path);
            let ticked = &given.chosen.ticked;
            keeps || tick.is_some_and(|tick| ticked.contains(&tick))
        };
        Output {
            is_kept: path
                .as_ref()
                .is_some_and(is_kept),
            path,
            frame: FrameId::new(id.clone(), &output),
        }
    }
}

/// Returns the inputs of `node`, one of `nodes`, and its outputs by name: its block's, or those
/// of its group.
pub(super) fn ports(
    node: &Node,
    nodes: &[Node],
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
        None => (Vec::new(), read(node, nodes)),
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
