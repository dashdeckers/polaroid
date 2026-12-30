//! The edit that pastes a fragment: the names the file lacks, then the nodes under fresh ids.

use polaroid_core::{Document, FrameId, Name, Node, Pointer};
use serde_json::Value;

use super::Fragment;
use crate::apply::group::{ends, within};
use crate::apply::names::rename;
use crate::apply::wires::{is_port, trim};
use crate::edit::{Around, Edit};
use crate::file::{has, names};
use crate::free::{fresh, numbered};
use crate::place::{List, Place, Root};

/// Returns the edit that brings `fragment` into `list`: the names the file lacks, then the nodes.
pub fn pasted(
    document: &Document,
    around: &Around,
    list: &List,
    fragment: &Fragment,
) -> Edit {
    let mut part = fragment.file(document);
    apart(document, around, &mut part);
    match list {
        // the file has no ends, so what read one is unwired
        List::File => part
            .nodes
            .retain(|node| !is_port(node)),
        List::Group(name)
            if !document
                .groups
                .contains_key(name) =>
        {
            let inner = Vec::from_iter((0..).zip(part.nodes.clone()));
            let (ins, outs) = ends(&part, around, &inner, &[], &[]);
            part.nodes = within(&inner, &ins, &outs);
        }
        _ => {}
    }
    let puts = names(&part)
        .filter(|name| !has(document, name.as_str()))
        .filter_map(|name| {
            let (field, body) = entry(&part, name)?;
            let place = Place {
                root: Root::File,
                at: Pointer::from(field).join(name.as_str()),
            };
            Some(Edit::Put(place, Some(body)))
        });
    let among = list
        .own(document)
        .unwrap_or_default();
    let add = Edit::Add(list.clone(), wired(&part.nodes, among));
    Edit::All(
        puts.chain([add])
            .collect(),
    )
}

/// Gives each name of `part` that is another thing in `document` a name that is free in both.
fn apart(
    document: &Document,
    around: &Around,
    part: &mut Document,
) {
    let other = |part: &Document| {
        names(part)
            .find(|name| has(document, name.as_str()) && entry(document, name) != entry(part, name))
            .cloned()
    };
    while let Some(name) = other(part) {
        let is_taken = |free: &str| {
            has(document, free)
                || has(part, free)
                || around
                    .blocks
                    .contains_key(free)
        };
        let free = Name::from(numbered(name.as_str(), 2, is_taken).as_str());
        if rename(part, &name, &free).is_err() {
            return;
        }
    }
}

/// Returns `nodes` under ids that are free among `among`, wired to each other and to no other.
fn wired(
    nodes: &[Node],
    among: &[Node],
) -> Vec<Node> {
    let ids = fresh(nodes, among);
    let pasted = |node: &Node| {
        let mut inputs = node
            .inputs
            .iter()
            .map(|input| {
                let frame = input.as_ref()?;
                // a node of `among` under this id may be another one, so the wire is let go
                let id = ids.get(&frame.node)?;
                Some(FrameId::new(id.clone(), &frame.output))
            })
            .collect();
        trim(&mut inputs);
        Node {
            id: ids
                .get(&node.id)
                .unwrap_or(&node.id)
                .clone(),
            inputs,
            ..node.clone()
        }
    };
    nodes
        .iter()
        .map(pasted)
        .collect()
}

/// Returns the entry `name` of `document` as the file writes it, with the field it is under.
fn entry(
    document: &Document,
    name: &Name,
) -> Option<(&'static str, Value)> {
    let group = document
        .groups
        .get(name)
        .and_then(|group| serde_json::to_value(group).ok());
    let found = [
        (
            "/expressions",
            document
                .expressions
                .get(name)
                .cloned(),
        ),
        (
            "/values",
            document
                .values
                .get(name)
                .cloned(),
        ),
        ("/groups", group),
    ];
    found
        .into_iter()
        .find_map(|(field, body)| Some((field, body?)))
}
