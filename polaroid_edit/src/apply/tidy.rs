//! What an edit takes along: what a `with` gave a hole that is gone, and what `ui` kept of a name.

use std::collections::HashSet;

use polaroid_core::names::{Kind, hole_names, holes_in, reference};
use polaroid_core::{Document, Name, Node};
use serde_json::{Map, Value};

use super::ui::kept;
use super::walk::{each, nodes, parts};
use crate::edit::Came;
use crate::place::{Spot, lists};
use crate::questions::users;

/// Drops from `after` what the edit that made it of `before` left with nothing to belong to.
pub(super) fn tidy(
    before: &Document,
    after: &mut Document,
    came: &Came,
) {
    given(before, after, came);
    for name in names(before) {
        if !names(after).any(|now| came.was(now) == *name) {
            kept(&mut after.ui, name.as_str(), None);
        }
    }
    while loose(before, after) {}
}

/// Drops each entry of a `with` whose hole the edit took out of a node, a group or a function.
fn given(
    before: &Document,
    after: &mut Document,
    came: &Came,
) {
    let mut closed = Vec::new();
    for (list, stand) in lists(after) {
        for (at, node) in stand
            .iter()
            .enumerate()
        {
            let spot = Spot {
                list: list.clone(),
                at,
            };
            let old = came
                .before(&spot)
                .and_then(|spot| {
                    spot.list
                        .own(before)?
                        .get(spot.at)
                });
            if let Some(old) =
                old.filter(|old| old.args != node.args || old.enabled != node.enabled)
            {
                closed.push((spot, gone(read(old), read(node))));
            }
        }
    }
    let groups: Vec<(Name, HashSet<String>)> = after
        .groups
        .iter()
        .filter_map(|(name, group)| {
            let old = before
                .groups
                .get(&came.was(name))?;
            let holes = gone(hole_names(old).into_iter(), hole_names(group).into_iter());
            (old.nodes != group.nodes).then(|| (name.clone(), holes))
        })
        .collect();
    let functions: Vec<(Name, HashSet<String>)> = after
        .expressions
        .iter()
        .filter_map(|(name, body)| {
            let old = before
                .expressions
                .get(&came.was(name))?;
            (old != body).then(|| (name.clone(), gone(holes_in(old), holes_in(body))))
        })
        .collect();
    for (spot, gone) in closed {
        if let Ok(node) = spot.node_mut(after) {
            less(&mut node.with, &gone);
        }
    }
    for (group, gone) in groups {
        nodes(after)
            .filter(|card| card.block == group.as_str())
            .for_each(|card| less(&mut card.with, &gone));
    }
    for (function, gone) in functions {
        let mut ungive = |value: &mut Value| {
            let is_call = reference(value).is_some_and(|call| {
                call.kind == Kind::Expression && call.name == function.as_str()
            });
            if let (true, Some(Value::Object(with))) = (is_call, value.get_mut("with")) {
                less(with, &gone);
            }
        };
        parts(after).for_each(|part| each(part, &mut ungive));
    }
}

/// Drops one entry with no name of a person's that the edit left unnamed and unplaced, if any.
fn loose(
    before: &Document,
    after: &mut Document,
) -> bool {
    let unnamed = |document: &Document| {
        document.ui["unnamed"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
            .map(Name::from)
            .collect::<Vec<Name>>()
    };
    let found = unnamed(after)
        .into_iter()
        .find(|name| !is_placed(after, name) && is_placed(before, name));
    let Some(name) = found else {
        return false;
    };
    after
        .expressions
        .shift_remove(&name);
    after
        .values
        .shift_remove(&name);
    kept(&mut after.ui, name.as_str(), None);
    true
}

/// Checks whether the entry `name` lies on a canvas as a chip, or is named anywhere.
fn is_placed(
    document: &Document,
    name: &Name,
) -> bool {
    let ui = &document.ui;
    let lies = |chips: &Value| {
        chips
            .get(name.as_str())
            .is_some()
    };
    let in_group = ui["groups"]
        .as_object()
        .into_iter()
        .flat_map(Map::values)
        .any(|group| lies(&group["chips"]));
    lies(&ui["chips"]) || in_group || !users(document, name).is_empty()
}

/// Returns the names of the expressions, the values and the groups of `document`.
fn names(document: &Document) -> impl Iterator<Item = &Name> {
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

/// Returns each hole of `node`, as it stands in its args and its `enabled`.
fn read(node: &Node) -> impl Iterator<Item = &str> {
    holes_in(&node.args).chain(holes_in(&node.enabled))
}

/// Returns the holes of `before` that are none of `after`.
fn gone<'a>(
    before: impl Iterator<Item = &'a str>,
    after: impl Iterator<Item = &'a str>,
) -> HashSet<String> {
    let after: HashSet<&str> = after.collect();
    before
        .filter(|hole| !after.contains(hole))
        .map(str::to_owned)
        .collect()
}

/// Takes the entries of `with` that give one of `gone` out of it.
fn less(
    with: &mut Map<String, Value>,
    gone: &HashSet<String>,
) {
    with.retain(|hole, _| !gone.contains(hole));
}
