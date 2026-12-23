//! The nodes of a group put where a card of it stood, meaning alone what they meant under it.

use std::collections::HashMap;
use std::iter::repeat_n;

use polaroid_core::names::fill;
use polaroid_core::{Document, FrameId, Name, Node, NodeId};
use serde_json::{Map, Value};

use super::wires::{is_port, led, trim};
use crate::edit::{Around, Came};
use crate::free::fresh;
use crate::place::Spot;
use crate::ui::{corner, moved};

/// What a wire inside a group reads once its nodes stand in the list of a card of it.
struct Leads<'a> {
    card: &'a Node,
    /// The nodes of the group, its ports among them.
    nodes: &'a [Node],
    /// The id each node of the group takes in the list.
    ids: HashMap<&'a NodeId, NodeId>,
}

impl Leads<'_> {
    /// Returns what reads `frame` in the group reads alone: the card's wire, or the node's frame.
    fn of(
        &self,
        frame: &FrameId,
    ) -> Option<FrameId> {
        let ports = |block| {
            self.nodes
                .iter()
                .filter(move |node| node.block == block)
        };
        let mut frame = frame;
        // what reads an output reads what that reads, which may be an output again
        for _ in self.nodes {
            let Some(output) = ports("output").find(|port| port.id == frame.node) else {
                break;
            };
            frame = output
                .inputs
                .first()?
                .as_ref()?;
        }
        if let Some(input) = ports("input").position(|port| port.id == frame.node) {
            return self
                .card
                .inputs
                .get(input)?
                .clone();
        }
        // a node of the list under this id may be another one, so the wire is let go
        let id = self
            .ids
            .get(&frame.node)?;
        Some(FrameId::new(id.clone(), &frame.output))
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
        nodes: &group.nodes,
        ids: fresh(
            inner
                .iter()
                .copied(),
            nodes,
        ),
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
    .map(|((x, y), (to_x, to_y))| (to_x - x, to_y - y));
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

/// Returns `node` as it stands alone: its holes filled by `given`, its wires led, moved by `shift`.
fn alone(
    node: &Node,
    given: &Map<String, Value>,
    leads: &Leads,
    shift: Option<(f64, f64)>,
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
    if let Some(by) = shift {
        moved(&mut node, by);
    }
    Ok(node)
}
