//! The edit that pastes a fragment: the names the file lacks, then the nodes under fresh ids.

use std::collections::HashMap;

use polaroid_core::{Document, FrameId, Name, Pointer};
use serde_json::Value;

use super::{Fragment, unused};
use crate::apply::group::{ends, within};
use crate::apply::names::rename;
use crate::apply::wires::{is_port, trim};
use crate::edit::{Around, Edit};
use crate::file::{has, names};
use crate::free::{free, fresh};
use crate::place::{List, Place, Root};

/// Returns the edit that brings `fragment` into `list`: the names the file lacks, then the nodes
/// and what is kept of them. Where it was copied from this file, a name the file has is what stands
/// there, and in the list it was copied from a wire to a node not copied leads there still.
pub fn pasted(
    document: &Document,
    around: &Around,
    list: &List,
    fragment: &Fragment,
) -> Edit {
    let mut part = fragment.file(document);
    let from = &fragment.from;
    if from.is_some() {
        let there = document.clone();
        part.expressions
            .extend(there.expressions);
        part.values
            .extend(there.values);
        part.groups
            .extend(there.groups);
        unused(&mut part);
    }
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
            let (field, body) = entry(&part, name.as_str())?;
            let place = Place {
                root: Root::File,
                at: Pointer::from(field).join(name.as_str()),
            };
            Some(Edit::Put(place, Some(body)))
        });
    let among = list
        .own(document)
        .unwrap_or_default();
    // elsewhere a node under an id that a wire names is another one
    let mut ids: HashMap<_, _> = among
        .iter()
        .filter(|_| from.as_ref() == Some(list))
        .map(|node| (&node.id, node.id.clone()))
        .collect();
    ids.extend(fresh(&part.nodes, among));
    let led = |frame: &FrameId| {
        let id = ids.get(&frame.node)?;
        Some(FrameId::new(id.clone(), &frame.output))
    };
    let mut nodes = part.nodes.clone();
    for node in &mut nodes {
        for input in &mut node.inputs {
            *input = input
                .as_ref()
                .and_then(led);
        }
        trim(&mut node.inputs);
        node.id = ids[&node.id].clone();
    }
    let add = Edit::Add(list.clone(), nodes);
    let keep = part
        .keep
        .iter()
        .filter(|_| *list == List::File)
        .filter_map(led)
        .map(|frame| Edit::Keep(frame, true));
    Edit::All(
        puts.chain([add])
            .chain(keep)
            .collect(),
    )
}

/// Gives each name of `part` that is another thing in `document` the next name, by number, that is
/// free in both or that `document` has for the same thing.
fn apart(
    document: &Document,
    around: &Around,
    part: &mut Document,
) {
    let mut named = Document {
        nodes: Vec::new(),
        ..part.clone()
    };
    let mut order = unused(&mut named);
    // names that name each other are left, in a file that the core finds at fault
    order.extend(names(&named).cloned());
    // a name is compared once those that it names have the names they keep
    for name in order.iter().rev() {
        let own = meaning(part, name.as_str());
        let is_taken = |other: &str| {
            has(document, other) && meaning(document, other) != own
                || has(part, other) && other != name.as_str()
                || around
                    .blocks
                    .contains_key(other)
        };
        let to = Name::from(free(name.as_str(), is_taken).as_str());
        if rename(part, name, &to).is_err() {
            return;
        }
    }
}

/// Returns what `name` is in `document`: its entry, but for what `ui` keeps of a group's nodes.
fn meaning(
    document: &Document,
    name: &str,
) -> Option<(&'static str, Value)> {
    let (field, mut body) = entry(document, name)?;
    if field == "/groups" {
        for node in body["nodes"].as_array_mut()? {
            node["ui"] = Value::Null;
        }
    }
    Some((field, body))
}

/// Returns the entry `name` of `document` as the file writes it, with the field it is under.
fn entry(
    document: &Document,
    name: &str,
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
