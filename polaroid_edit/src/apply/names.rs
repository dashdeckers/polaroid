//! Expressions, values and groups renamed, and moved in their list.

use indexmap::IndexMap;
use polaroid_core::names::reference;
use polaroid_core::{Document, Name};
use serde_json::Value;

use super::ui::kept;
use super::walk::{each, nodes, parts};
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
    let inner = document
        .groups
        .get(from)
        .map(|group| group.nodes.len());
    let is_found = renamed(&mut document.expressions, from, to)
        || renamed(&mut document.values, from, to)
        || renamed(&mut document.groups, from, to);
    if !is_found {
        return Err(nothing(from));
    }
    let mut name = |value: &mut Value| named(value, from.as_str(), to.as_str());
    parts(document).for_each(|part| each(part, &mut name));
    nodes(document)
        .filter(|card| card.block == from.as_str())
        .for_each(|card| card.block = to.to_string());
    kept(&mut document.ui, from.as_str(), Some(to.as_str()));
    let mut came = Came::default();
    if let Some(inner) = inner {
        let (from, to) = (List::Group(from.clone()), List::Group(to.clone()));
        let stood = Came::of(&from, (0..inner).map(Some));
        came.nodes.extend(
            stood
                .nodes
                .into_values()
                .map(|stood| (to.clone(), stood)),
        );
        came.nodes
            .insert(from, Vec::new());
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

/// Names `to` where `value` is a reference to `from`.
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
}
