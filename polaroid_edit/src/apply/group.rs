//! A group made of nodes of a list, with a card of it where they stood.

mod ports;

use std::iter::repeat_n;
use std::mem;

use polaroid_core::names::hole_names;
use polaroid_core::{Document, FrameId, Group, Name, Node, NodeId};
use serde_json::{Map, Value, json};

use self::ports::{Port, Stood, has, port, ports, wires};
use super::wires::{is_port, led};
use crate::add::plain;
use crate::edit::{Around, Came};
use crate::file::names;
use crate::free::numbered;
use crate::place::List;
use crate::ui::{corner, whole};

/// Moves the nodes at `places` of `list` into a new group `name`, and puts a card of it there.
pub(super) fn group(
    document: &mut Document,
    around: &Around,
    list: &List,
    places: &[usize],
    name: &Name,
) -> Result<Came, String> {
    if let Some(why) = Name::refused(names(document).chain([name])) {
        return Err(why);
    }
    let stood = mem::take(list.nodes_mut(document)?);
    if let Some(at) = places
        .iter()
        .find(|at| **at >= stood.len())
    {
        return Err(format!("{list} has no node {at}"));
    }
    let (inner, outer): (Vec<Stood>, Vec<Stood>) = stood
        .into_iter()
        .enumerate()
        .partition(|(at, node)| places.contains(at) && !is_port(node));
    let Some((first, _)) = inner.first() else {
        return Err("there is no node to group".to_owned());
    };
    let kept = match list {
        List::File => document
            .keep
            .as_slice(),
        _ => &[],
    };
    let (ins, outs) = ends(document, around, &inner, &outer, kept);
    let made = Group {
        defaults: Map::new(),
        nodes: within(&inner, &ins, &outs),
    };
    let id = NodeId::from(numbered(name.as_str(), 1, |id| has(&outer, id)).as_str());
    let card = card(id.clone(), name, &made, &ins, &inner);
    let before = outer
        .iter()
        .filter(|(at, _)| at < first)
        .count();
    let places = |stood: &[Stood]| -> Vec<Option<usize>> {
        stood
            .iter()
            .map(|(at, _)| Some(*at))
            .collect()
    };
    let mut around = places(&outer);
    around.insert(before, None);
    let inside = repeat_n(None, ins.len())
        .chain(places(&inner))
        .chain(repeat_n(None, outs.len()));
    let mut came = Came::of(list, around);
    came.nodes
        .extend(Came::from(&List::Group(name.clone()), list, inside).nodes);
    let mut nodes: Vec<Node> = outer
        .into_iter()
        .map(|(_, node)| node)
        .collect();
    nodes.insert(before, card);
    *list.nodes_mut(document)? = nodes;
    document
        .groups
        .insert(name.clone(), made);
    led(document, list, |frame| {
        Some(Some(FrameId::new(id.clone(), port(&outs, frame)?.as_str())))
    });
    Ok(came)
}

/// Returns the inputs and the outputs of a group of `inner`: an input for each frame they read and
/// none of them gives, and an output for each they give that `outer` reads, `kept` has or none of
/// them reads.
pub(crate) fn ends(
    document: &Document,
    around: &Around,
    inner: &[Stood],
    outer: &[Stood],
    kept: &[FrameId],
) -> (Vec<Port>, Vec<Port>) {
    let gives = inner
        .iter()
        // a pasted end is the end it was
        .filter(|(_, node)| !is_port(node))
        .flat_map(|(_, node)| {
            let block = around
                .blocks
                .get(&node.block)
                .into_iter()
                .flatten()
                .map(String::as_str);
            let ends = around
                .group(document, &node.block)
                .into_iter()
                .flat_map(|group| &group.nodes)
                .filter(|end| end.block == "output")
                .map(|end| end.id.as_str());
            block
                .chain(ends)
                .map(move |output| FrameId::new(node.id.clone(), output))
        });
    let unread: Vec<FrameId> = gives
        .filter(|frame| !wires(inner).any(|read| read == frame))
        .collect();
    let is_inner = |frame: &&FrameId| has(inner, frame.node.as_str());
    let ins = ports("in", wires(inner).filter(|frame| !is_inner(frame)), inner);
    let outs = ports(
        "out",
        wires(outer)
            .chain(kept)
            .filter(is_inner)
            .chain(&unread),
        inner,
    );
    (ins, outs)
}

/// Returns the nodes of the group: its inputs, `inner` reading them, and its outputs.
pub(crate) fn within(
    inner: &[Stood],
    ins: &[Port],
    outs: &[Port],
) -> Vec<Node> {
    let inputs = ins
        .iter()
        .map(|(id, _)| plain(id.clone(), "input", Vec::new()));
    let moved = inner
        .iter()
        .map(|(_, node)| {
            let mut node = node.clone();
            for frame in node
                .inputs
                .iter_mut()
                .flatten()
            {
                if let Some(id) = port(ins, frame) {
                    *frame = FrameId::new(id.clone(), "frame");
                }
            }
            node
        });
    let outputs = outs
        .iter()
        .map(|(id, frame)| plain(id.clone(), "output", vec![Some(frame.clone())]));
    inputs
        .chain(moved)
        .chain(outputs)
        .collect()
}

/// Returns the card `id` of the group `made`, wired as `ins` say, each hole given from above.
fn card(
    id: NodeId,
    name: &Name,
    made: &Group,
    ins: &[Port],
    inner: &[Stood],
) -> Node {
    let inputs = ins
        .iter()
        .map(|(_, frame)| Some(frame.clone()))
        .collect();
    let with = hole_names(made)
        .into_iter()
        .map(|hole| (hole.to_owned(), json!({ "$arg": hole })))
        .collect();
    let lies = corner(
        inner
            .iter()
            .map(|(_, node)| node),
    );
    Node {
        with,
        ui: lies.map_or(
            Value::Null,
            |(x, y)| json!({ "x": whole(x), "y": whole(y) }),
        ),
        ..plain(id, name.as_str(), inputs)
    }
}
