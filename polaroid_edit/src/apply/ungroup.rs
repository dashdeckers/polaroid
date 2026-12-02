//! The nodes of a group put where a card of it stood, meaning alone what they meant under it.

use std::collections::{HashMap, HashSet};
use std::iter::repeat_n;

use polaroid_core::names::fill;
use polaroid_core::{Document, FrameId, Name, Node, NodeId};
use serde_json::{Map, Value};

use super::ui::corner;
use super::wires::{is_port, led, trim};
use crate::edit::{Around, Came};
use crate::place::Spot;
use crate::questions::numbered;

/// What a wire inside a group reads once its nodes stand in the list of a card of it.
struct Leads<'a> {
    card: &'a Node,
    /// The ids of the group's `input` nodes, in their order.
    inputs: Vec<&'a NodeId>,
    /// The id each node of the group takes in the list.
    ids: HashMap<&'a NodeId, NodeId>,
}

impl Leads<'_> {
    /// Returns what reads `frame` in the group reads alone: the card's wire, or the node's frame.
    fn of(
        &self,
        frame: &FrameId,
    ) -> Option<FrameId> {
        let id = match self
            .inputs
            .iter()
            .position(|id| **id == frame.node)
        {
            Some(input) => {
                return self
                    .card
                    .inputs
                    .get(input)?
                    .clone();
            }
            None => self
                .ids
                .get(&frame.node),
        };
        Some(FrameId::new(
            id.unwrap_or(&frame.node)
                .clone(),
            &frame.output,
        ))
    }
}

/// Puts the nodes of the group of the card at `spot` where the card stood, their holes filled.
pub(super) fn ungroup(
    document: &mut Document,
    around: &Around,
    spot: &Spot,
) -> Result<Came, String> {
    let card = spot
        .node_mut(document)?
        .clone();
    let name = Name::from(card.block.as_str());
    let Some(group) = document
        .groups
        .get(&name)
        .or_else(|| {
            around
                .groups
                .get(&name)
        })
        .cloned()
    else {
        return Err(format!("`{}` is a card of no group", card.id));
    };
    let nodes = spot
        .list
        .nodes_mut(document)?;
    let inner: Vec<&Node> = group
        .nodes
        .iter()
        .filter(|node| !is_port(node))
        .collect();
    let leads = Leads {
        card: &card,
        inputs: group
            .nodes
            .iter()
            .filter(|node| node.block == "input")
            .map(|node| &node.id)
            .collect(),
        ids: fresh(&inner, nodes),
    };
    let mut given = group
        .defaults
        .clone();
    given.extend(card.with.clone());
    let shift = corner(
        inner
            .iter()
            .copied(),
    )
    .zip(corner([&card]))
    .map(|((x, y), (to_x, to_y))| {
        [
            ("x", to_x - x),
            ("y", to_y - y),
        ]
    });
    let alone = inner
        .iter()
        .map(|node| alone(node, &given, &leads, shift))
        .collect::<Result<Vec<Node>, String>>()
        .map_err(|why| format!("`{}` is not ungrouped: {why}", card.id))?;
    let stood = (0..spot.at)
        .map(Some)
        .chain(repeat_n(None, alone.len()))
        .chain((spot.at + 1..nodes.len()).map(Some));
    let came = Came::of(&spot.list, stood);
    nodes.splice(spot.at..=spot.at, alone);
    led(document, &spot.list, |frame| {
        let shown = group
            .nodes
            .iter()
            .find(|port| port.block == "output" && port.id.as_str() == frame.output)
            .and_then(|port| {
                port.inputs
                    .first()?
                    .as_ref()
            });
        (frame.node == card.id).then(|| leads.of(shown?))
    });
    Ok(came)
}

/// Returns the id each of `inner` takes among `nodes`: its own, or a fresh one where it is taken.
fn fresh<'a>(
    inner: &[&'a Node],
    nodes: &[Node],
) -> HashMap<&'a NodeId, NodeId> {
    let mut taken: HashSet<String> = nodes
        .iter()
        .map(|node| node.id.to_string())
        .collect();
    let mut id = |node: &'a Node| {
        let id = match taken.contains(node.id.as_str()) {
            true => numbered(&node.block, 1, |id| taken.contains(id)),
            false => node.id.to_string(),
        };
        taken.insert(id.clone());
        (&node.id, NodeId::from(id.as_str()))
    };
    inner
        .iter()
        .map(|node| id(node))
        .collect()
}

/// Returns `node` as it stands alone: its holes filled by `given`, its wires led, moved by `shift`.
fn alone(
    node: &Node,
    given: &Map<String, Value>,
    leads: &Leads,
    shift: Option<[(&str, f64); 2]>,
) -> Result<Node, String> {
    let mut node = node.clone();
    let mut open = given.clone();
    open.retain(|hole, _| {
        !node
            .with
            .contains_key(hole)
    });
    fill(&mut node.args, &open)?;
    fill(&mut node.enabled, &open)?;
    node.with
        .values_mut()
        .try_for_each(|entry| fill(entry, given))?;
    node.inputs = node
        .inputs
        .iter()
        .map(|input| leads.of(input.as_ref()?))
        .collect();
    trim(&mut node.inputs);
    if let Some(id) = leads
        .ids
        .get(&node.id)
    {
        node.id = id.clone();
    }
    for (key, by) in shift
        .into_iter()
        .flatten()
    {
        if let Some(at) = node.ui[key].as_f64() {
            node.ui[key] = (at + by).into();
        }
    }
    Ok(node)
}
