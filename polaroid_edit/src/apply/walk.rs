//! Every part of the file a reference may stand in, and every value in such a part.

use polaroid_core::{Document, Name, Node};
use serde_json::Value;

/// Returns each node of the file and of its groups.
pub(super) fn nodes(document: &mut Document) -> impl Iterator<Item = &mut Node> {
    let inner = document
        .groups
        .values_mut()
        .flat_map(|group| &mut group.nodes);
    document
        .nodes
        .iter_mut()
        .chain(inner)
}

/// Returns each part of the file a reference may stand in: of nodes, named things and defaults.
pub(super) fn parts(document: &mut Document) -> impl Iterator<Item = &mut Value> {
    let Document {
        nodes,
        expressions,
        values,
        groups,
        ..
    } = document;
    let (defaults, inner): (Vec<_>, Vec<_>) = groups
        .values_mut()
        .map(|group| {
            (
                group
                    .defaults
                    .values_mut(),
                &mut group.nodes,
            )
        })
        .unzip();
    let written = nodes
        .iter_mut()
        .chain(
            inner
                .into_iter()
                .flatten(),
        )
        .flat_map(|node| {
            [
                &mut node.args,
                &mut node.enabled,
            ]
            .into_iter()
            .chain(
                node.with
                    .values_mut(),
            )
        });
    written
        .chain(expressions.values_mut())
        .chain(values.values_mut())
        .chain(
            defaults
                .into_iter()
                .flatten(),
        )
}

/// Visits `value` and then every value in it, at any depth.
pub(super) fn each(
    value: &mut Value,
    visit: &mut impl FnMut(&mut Value),
) {
    visit(value);
    match value {
        Value::Array(items) => items
            .iter_mut()
            .for_each(|item| each(item, visit)),
        Value::Object(fields) => fields
            .values_mut()
            .for_each(|field| each(field, visit)),
        _ => {}
    }
}

/// Returns the names of the expressions, the values and the groups of `document`.
pub(super) fn names(document: &Document) -> impl Iterator<Item = &Name> {
    document
        .expressions
        .keys()
        .chain(
            document
                .values
                .keys(),
        )
        .chain(
            document
                .groups
                .keys(),
        )
}
