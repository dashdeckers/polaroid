//! Expressions, values and groups renamed, and moved in their list.

use indexmap::IndexMap;
use polaroid_core::names::reference;
use polaroid_core::{Document, Name};
use serde_json::Value;

use super::ui::renamed as kept;
use crate::edit::Came;
use crate::place::List;
use crate::questions::names;

/// Gives the expression, value or group `from` the name `to`, everywhere it is named.
pub(super) fn rename(
    document: &mut Document,
    from: &Name,
    to: &Name,
) -> Result<Came, String> {
    if from == to {
        return Ok(Came::default());
    }
    let others = document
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
        .filter(|name| *name != from);
    if let Some(why) = Name::refused(others.chain([to])) {
        return Err(why);
    }
    let nodes = document
        .groups
        .get(from)
        .map(|group| group.nodes.len());
    let is_found = renamed(&mut document.expressions, from, to)
        || renamed(&mut document.values, from, to)
        || renamed(&mut document.groups, from, to);
    if !is_found {
        return Err(nothing(from));
    }
    parts(document).for_each(|part| named(part, from.as_str(), to.as_str()));
    cards(document)
        .filter(|card| *card == from.as_str())
        .for_each(|card| *card = to.to_string());
    kept(&mut document.ui, from.as_str(), to.as_str());
    let mut came = Came::default();
    if let Some(nodes) = nodes {
        came = Came::of(&List::Group(from.clone()), (0..nodes).map(Some));
        let stood = came
            .nodes
            .remove(&List::Group(from.clone()))
            .unwrap_or_default();
        came.nodes.extend([
            (List::Group(from.clone()), Vec::new()),
            (List::Group(to.clone()), stood),
        ]);
    }
    came.names
        .push((from.clone(), to.clone()));
    Ok(came)
}

/// Moves the expression, value or group `name` to the place `to` of its list, the last at most.
pub(super) fn order(
    document: &mut Document,
    name: &Name,
    to: usize,
) -> Result<Came, String> {
    let is_found = placed(&mut document.expressions, name, to)
        || placed(&mut document.values, name, to)
        || placed(&mut document.groups, name, to);
    match is_found {
        true => Ok(Came::default()),
        false => Err(nothing(name)),
    }
}

/// Says that the file has no expression, value or group `name`.
fn nothing(name: &Name) -> String {
    format!("the file has nothing called `{name}`")
}

/// Gives the entry `from` of `named` the name `to` where it stands, and says if it was there.
fn renamed<T>(
    named: &mut IndexMap<Name, T>,
    from: &Name,
    to: &Name,
) -> bool {
    let Some((at, _, entry)) = named.shift_remove_full(from) else {
        return false;
    };
    named.shift_insert(at, to.clone(), entry);
    true
}

/// Moves the entry `name` of `named` to the place `to`, the last at most, and says if it was there.
fn placed<T>(
    named: &mut IndexMap<Name, T>,
    name: &Name,
    to: usize,
) -> bool {
    let Some(from) = named.get_index_of(name) else {
        return false;
    };
    named.move_index(
        from,
        to.min(
            named
                .len()
                .saturating_sub(1),
        ),
    );
    true
}

/// Returns each part of the file a reference may stand in: of nodes, named things and defaults.
fn parts(document: &mut Document) -> impl Iterator<Item = &mut Value> {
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

/// Returns the block of each node of the file and of its groups, which may name a group.
fn cards(document: &mut Document) -> impl Iterator<Item = &mut String> {
    let inner = document
        .groups
        .values_mut()
        .flat_map(|group| &mut group.nodes);
    document
        .nodes
        .iter_mut()
        .chain(inner)
        .map(|node| &mut node.block)
}

/// Names `to` wherever `value` names `from`, at any depth.
fn named(
    value: &mut Value,
    from: &str,
    to: &str,
) {
    let key = reference(value)
        .filter(|reference| names(reference, from))
        .map(|reference| reference.kind.key());
    if let Some(key) = key {
        value[key] = to.into();
    }
    match value {
        Value::Array(items) => items
            .iter_mut()
            .for_each(|item| named(item, from, to)),
        Value::Object(fields) => fields
            .values_mut()
            .for_each(|field| named(field, from, to)),
        _ => {}
    }
}
