//! Questions a window asks of the file: who names a name, the holes of a node, a free id or name.

use polaroid_core::names::{Kind, Reference, holes_in, reference};
use polaroid_core::{Document, Name, NodeId, Pointer};
use serde_json::Value;

use crate::edit::Around;
use crate::place::{List, Place, Root, Spot, lists};

/// Returns every place that names `name`: a reference to it, or the block of a card of it.
pub fn users(
    document: &Document,
    name: &Name,
) -> Vec<Place> {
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
            if node.block == name {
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

/// Returns the holes of the node at `spot`, in the order they first stand in its args.
pub fn holes(
    document: &Document,
    around: &Around,
    spot: &Spot,
) -> Vec<String> {
    let mut found: Vec<String> = Vec::new();
    let read = spot
        .node(document, around)
        .into_iter()
        .flat_map(|node| holes_in(&node.args).chain(holes_in(&node.enabled)));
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

/// Returns an id no node of `list` has: `limit_1`, `limit_2`, …
pub fn free_id(
    document: &Document,
    list: &List,
    stem: &str,
) -> NodeId {
    let nodes = lists(document)
        .find(|(own, _)| own == list)
        .map_or(&[][..], |(_, nodes)| nodes);
    let is_taken = |id: &str| {
        nodes
            .iter()
            .any(|node| node.id.as_str() == id)
    };
    numbered(stem, 1, is_taken)
        .as_str()
        .into()
}

/// Returns a name no expression, value, group or block has: `clean`, `clean_2`, …
pub fn free_name(
    document: &Document,
    around: &Around,
    stem: &str,
) -> Name {
    let is_taken = |name: &str| {
        document
            .expressions
            .contains_key(name)
            || document
                .values
                .contains_key(name)
            || document
                .groups
                .contains_key(name)
            || around
                .groups
                .contains_key(name)
            || around
                .blocks
                .contains(name)
    };
    match is_taken(stem) {
        true => numbered(stem, 2, is_taken)
            .as_str()
            .into(),
        false => stem.into(),
    }
}

/// Checks whether `reference` names the expression or the value `name`.
pub(crate) fn names(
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
    if reference(value).is_some_and(|reference| names(&reference, name)) {
        found.push(Place {
            root: root.clone(),
            at,
        });
    }
}

/// Returns the first of `stem_n`, with `n` from `from` on, that `is_taken` does not know.
fn numbered(
    stem: &str,
    from: usize,
    is_taken: impl Fn(&str) -> bool,
) -> String {
    let mut n = from;
    loop {
        let name = format!("{stem}_{n}");
        if !is_taken(&name) {
            return name;
        }
        n += 1;
    }
}
