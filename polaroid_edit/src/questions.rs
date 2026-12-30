//! Questions a window asks of the file: who names a name, and the holes of a node.

use polaroid_core::names::{Kind, Reference, hole_names, holes_in, reference};
use polaroid_core::{Document, Name, Pointer};
use serde_json::Value;

use crate::edit::Around;
use crate::file::lists;
use crate::place::{Place, Root, Spot};

/// Returns every place that names `name`: a reference to it, or the block of a card of it.
pub fn users(
    document: &Document,
    name: &Name,
) -> Vec<Place> {
    let is_entry = document
        .expressions
        .contains_key(name)
        || document
            .values
            .contains_key(name);
    let name = name.as_str();
    let mut found = Vec::new();
    for (list, nodes) in lists(document) {
        for (at, node) in nodes
            .iter()
            .enumerate()
        {
            let root = Root::Node(Spot {
                list: list.clone(),
                at,
            });
            if !is_entry && node.block == name {
                found.push(Place {
                    root: root.clone(),
                    at: "/block".into(),
                });
            }
            named(&node.args, name, &root, "/args".into(), &mut found);
            named(&node.enabled, name, &root, "/enabled".into(), &mut found);
            for (hole, given) in &node.with {
                named(
                    given,
                    name,
                    &root,
                    Pointer::from("/with").join(hole),
                    &mut found,
                );
            }
        }
    }
    let entries = [
        ("/expressions", &document.expressions),
        ("/values", &document.values),
    ];
    for (field, entries) in entries {
        for (entry, body) in entries {
            let at = Pointer::from(field).join(entry.as_str());
            named(body, name, &Root::File, at, &mut found);
        }
    }
    for (group, inner) in &document.groups {
        let at = Pointer::from("/groups")
            .join(group.as_str())
            .join("defaults");
        for (hole, default) in &inner.defaults {
            named(default, name, &Root::File, at.join(hole), &mut found);
        }
    }
    found
}

/// Returns the holes of the node at `spot`, in the order they first stand in its args, or for
/// a card of a group in the nodes of that group.
pub fn holes(
    document: &Document,
    around: &Around,
    spot: &Spot,
) -> Vec<String> {
    let mut found: Vec<String> = Vec::new();
    let node = spot.node(document, around);
    let group = node.and_then(|node| around.group(document, &node.block));
    let read = node
        .into_iter()
        .flat_map(|node| holes_in(&node.args).chain(holes_in(&node.enabled)))
        .chain(
            group
                .into_iter()
                .flat_map(hole_names),
        );
    for hole in read {
        if !found
            .iter()
            .any(|seen| seen == hole)
        {
            found.push(hole.to_owned());
        }
    }
    found
}

/// Checks whether `reference` names the expression or the value `name`.
pub(crate) fn is_to(
    reference: &Reference,
    name: &str,
) -> bool {
    matches!(reference.kind, Kind::Expression | Kind::Value) && reference.name == name
}

/// Adds to `found` each place at `at` and below where `value` names `name`.
fn named(
    value: &Value,
    name: &str,
    root: &Root,
    at: Pointer,
    found: &mut Vec<Place>,
) {
    let below: Vec<(String, &Value)> = match value {
        Value::Array(items) => items
            .iter()
            .enumerate()
            .map(|(row, item)| (row.to_string(), item))
            .collect(),
        Value::Object(fields) => fields
            .iter()
            .map(|(key, field)| (key.clone(), field))
            .collect(),
        _ => Vec::new(),
    };
    for (key, part) in below {
        named(part, name, root, at.join(&key), found);
    }
    if reference(value).is_some_and(|reference| is_to(&reference, name)) {
        found.push(Place {
            root: root.clone(),
            at,
        });
    }
}
