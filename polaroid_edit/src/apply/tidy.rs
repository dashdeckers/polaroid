//! What an edit takes along: what a `with` or a default gave a hole that is gone, and what `ui`
//! kept of a name.

use std::collections::HashSet;

use polaroid_core::names::{Kind, hole_names, holes_in};
use polaroid_core::{Document, Name, Node, Pointer};
use serde_json::{Map, Value, json};

use super::put::put;
use crate::drop::entry::held;
use crate::edit::{Around, Came};
use crate::file::{lists, names};
use crate::place::{Place, Root, Spot};
use crate::questions::{users, uses};
use crate::ui::kept;

/// Drops from `after` what the edit that made it of `before` left with nothing to belong to.
pub(super) fn tidy(
    before: &Document,
    after: &mut Document,
    came: &Came,
) -> Result<(), String> {
    // an entry that goes may hold the last use of a hole of what it stands in
    let mut stood = before.clone();
    while stood != *after {
        stood = after.clone();
        given(before, after, came)?;
    }
    for name in names(before) {
        if !names(after).any(|now| came.was(now) == *name) {
            kept(&mut after.ui, name.as_str(), None);
        }
    }
    while loose(before, after) {}
    Ok(())
}

/// Drops each entry of a `with`, and each default of a group, whose hole the edit took out of a
/// node, a group or a function, and the `with` of a call that this leaves empty.
fn given(
    before: &Document,
    after: &mut Document,
    came: &Came,
) -> Result<(), String> {
    let mut givers: Vec<(Place, HashSet<String>)> = Vec::new();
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
                let giver = Place {
                    root: Root::Node(spot),
                    at: "/with".into(),
                };
                givers.push((giver, gone(read(old), read(node))));
            }
        }
    }
    let groups = after
        .groups
        .iter()
        .filter_map(|(name, group)| {
            let old = before
                .groups
                .get(&came.was(name))?;
            let holes = gone(hole_names(old).into_iter(), hole_names(group).into_iter());
            (old.nodes != group.nodes).then_some((name, "block", holes))
        });
    let functions = after
        .expressions
        .iter()
        .filter_map(|(name, body)| {
            let old = before
                .expressions
                .get(&came.was(name))?;
            let holes = gone(holes_in(old), holes_in(body));
            (old != body).then_some((name, Kind::Expression.key(), holes))
        });
    for (name, by, holes) in groups.chain(functions) {
        if by == "block" {
            let defaults = Place {
                root: Root::File,
                at: Pointer::from("/groups")
                    .join(name.as_str())
                    .join("defaults"),
            };
            givers.push((defaults, holes.clone()));
        }
        for (user, key) in uses(after, name) {
            if key == by {
                let with = Place {
                    at: user.at.join("with"),
                    root: user.root,
                };
                givers.push((with, holes.clone()));
            }
        }
    }
    for (giver, holes) in givers {
        for hole in holes {
            let entry = Place {
                root: giver.root.clone(),
                at: giver.at.join(&hole),
            };
            put(after, &entry, None)?;
        }
        // a call that gives nothing more is written without its `with`
        if held(after, &Around::default(), &giver) == Some(&json!({})) {
            put(after, &giver, None)?;
        }
    }
    Ok(())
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
