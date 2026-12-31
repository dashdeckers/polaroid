//! Nodes added, removed, renamed and kept.

use polaroid_core::{Document, FrameId, Group, Name, Node, NodeId};
use serde_json::Map;

use super::wires::{follow, unplug};
use crate::edit::Came;
use crate::place::{List, Spot};

/// Adds `nodes` to the end of `list`, a group being made where the file has none of that name.
pub(super) fn add(
    document: &mut Document,
    list: &List,
    nodes: &[Node],
) -> Result<Came, String> {
    if let List::Group(name) = list {
        let inside = nodes
            .iter()
            .find(|card| reaches(document, &card.block, name));
        if let Some(card) = inside {
            return Err(format!(
                "the group `{name}` would hold itself, in `{}`",
                card.id
            ));
        }
        let empty = || Group {
            defaults: Map::new(),
            nodes: Vec::new(),
        };
        document
            .groups
            .entry(name.clone())
            .or_insert_with(empty);
    }
    let into = list.nodes_mut(document)?;
    let stood = (0..into.len()).map(Some);
    let came = Came::of(
        list,
        stood.chain(
            nodes
                .iter()
                .map(|_| None),
        ),
    );
    into.extend(
        nodes
            .iter()
            .cloned(),
    );
    Ok(came)
}

/// Removes the nodes at `places` of `list`, with the kept frames of them; what read a step of one
/// input reads what it read.
pub(super) fn remove(
    document: &mut Document,
    list: &List,
    places: &[usize],
) -> Result<Came, String> {
    let stood = list
        .nodes_mut(document)?
        .len();
    if let Some(at) = places
        .iter()
        .find(|at| **at >= stood)
    {
        return Err(format!("{list} has no node {at}"));
    }
    for at in (0..stood)
        .rev()
        .filter(|at| places.contains(at))
    {
        let nodes = list.nodes_mut(document)?;
        let input = input_of(nodes, at);
        let node = nodes.remove(at);
        follow(document, list, &node, None);
        if let (List::Group(group), Some(input)) = (list, input) {
            unplug(document, group, input);
        }
    }
    let stay = (0..stood).filter(|at| !places.contains(at));
    Ok(Came::of(list, stay.map(Some)))
}

/// Gives the node at `spot` the id `id`, in every wire and kept frame that names it, unless
/// another node of its list has it.
pub(super) fn rename(
    document: &mut Document,
    spot: &Spot,
    id: &NodeId,
) -> Result<Came, String> {
    let nodes = spot
        .list
        .nodes_mut(document)?;
    let is_taken = nodes
        .iter()
        .enumerate()
        .any(|(at, node)| at != spot.at && node.id == *id);
    if is_taken {
        return Err(format!("the id `{id}` is taken"));
    }
    let node = spot.node_mut(document)?;
    let before = node.clone();
    node.id = id.clone();
    follow(document, &spot.list, &before, Some(id));
    Ok(Came::default())
}

/// Keeps `frame`, once, or lets it go.
pub(super) fn keep(
    document: &mut Document,
    frame: &FrameId,
    is_kept: bool,
) {
    let keep = &mut document.keep;
    match is_kept {
        true if keep.contains(frame) => {}
        true => keep.push(frame.clone()),
        false => keep.retain(|kept| kept != frame),
    }
}

/// Checks whether the block `block` is the group `name`, or a group whose nodes lead to it.
fn reaches(
    document: &Document,
    block: &str,
    name: &Name,
) -> bool {
    let mut seen = vec![block];
    let mut at = 0;
    while let Some(block) = seen
        .get(at)
        .copied()
    {
        if block == name.as_str() {
            return true;
        }
        let inner = document
            .groups
            .get(block)
            .into_iter()
            .flat_map(|group| &group.nodes)
            .map(|node| node.block.as_str());
        for block in inner {
            if !seen.contains(&block) {
                seen.push(block);
            }
        }
        at += 1;
    }
    false
}

/// Returns which input of a card the node at `at` is: the `input` nodes before it, if it is one.
fn input_of(
    nodes: &[Node],
    at: usize,
) -> Option<usize> {
    let is_input = |node: &&Node| node.block == "input";
    nodes
        .get(at)
        .filter(is_input)?;
    Some(
        nodes
            .iter()
            .take(at)
            .filter(is_input)
            .count(),
    )
}
