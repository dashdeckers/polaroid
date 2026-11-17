//! The faults of the whole file: version, ids, outputs, names, libraries, directory, expressions.

use std::collections::HashSet;
use std::iter::once;

use indexmap::IndexMap;
use polars::VERSION;
use serde_json::{Map, Value};

use super::path;
use crate::document::{Document, Group, Node};
use crate::fault::{Fault, Stage};
use crate::id::{Name, NodeId};
use crate::names::{children, unread};
use crate::registry::Registry;

/// Returns the first fault of the file as a whole, if it has one.
pub(super) fn refused(
    document: &Document,
    registry: &Registry,
) -> Option<Fault> {
    let names = document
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
        );
    version(document)
        .or_else(|| ids(document))
        .or_else(|| outputs(document))
        .or_else(|| Name::refused(names))
        .or_else(|| taken(document, registry))
        .or_else(|| libraries(document))
        .map(|why| Fault::new(Stage::File, why))
}

/// Returns the names of the output directory, or its fault, which stops no other step.
pub(super) fn directory(document: &Document) -> Result<Vec<String>, Fault> {
    path::directory(&document.directory).map_err(|why| Fault::new(Stage::File, why))
}

/// Returns a fault for each named expression with no reference that is no expression; none stops.
pub(super) fn expressions(document: &Document) -> impl Iterator<Item = Fault> + '_ {
    document
        .expressions
        .iter()
        .filter_map(|(name, body)| unread(name.as_str(), body))
        .map(|why| Fault::new(Stage::File, why))
}

/// Returns why the file is for another version of Polars.
fn version(document: &Document) -> Option<String> {
    (document.polars != VERSION).then(|| {
        format!(
            "the file is for Polars {}, and this is Polars {VERSION}",
            document.polars
        )
    })
}

/// Returns why an id of the file or of a group is refused; a group's reason starts with its name.
fn ids(document: &Document) -> Option<String> {
    let groups = document
        .groups
        .iter()
        .map(|(name, group)| (Some(name), &group.nodes));
    once((None, &document.nodes))
        .chain(groups)
        .find_map(|(group, nodes)| {
            let why = NodeId::refused(
                nodes
                    .iter()
                    .map(|node| &node.id),
            )?;
            Some(match group {
                Some(name) => format!("group `{name}`: {why}"),
                None => why,
            })
        })
}

/// Returns why an output is refused: it names no node of the file, or it is named twice.
fn outputs(document: &Document) -> Option<String> {
    let mut seen = HashSet::new();
    document
        .outputs
        .iter()
        .find_map(|output| {
            let is_named = document
                .nodes
                .iter()
                .any(|node| node.id == output.node);
            match is_named {
                false => Some(format!("output '{output}' names no node of the file")),
                true => (!seen.insert(output)).then(|| format!("output '{output}' is named twice")),
            }
        })
}

/// Returns why a group is refused for having the name of a block, or a `.` in its name.
fn taken(
    document: &Document,
    registry: &Registry,
) -> Option<String> {
    document
        .groups
        .keys()
        .find_map(|name| {
            let dotted = name
                .as_str()
                .contains('.')
                .then(|| {
                    format!("the group `{name}` has a `.`, which only a group of a plugin has")
                });
            registry
                .ports(name.as_str())
                .map(|_| format!("the group `{name}` has the name of a block"))
                .or(dotted)
        })
}

/// Returns why a group of a plugin is refused whole: by an id, or for calling a library by path.
pub(super) fn whole(
    name: &Name,
    group: &Group,
) -> Option<String> {
    if !name
        .as_str()
        .contains('.')
    {
        return None;
    }
    let calls = written(&group.nodes)
        .chain(
            group
                .defaults
                .values(),
        )
        .any(calls_library);
    NodeId::refused(
        group
            .nodes
            .iter()
            .map(|node| &node.id),
    )
    .or_else(|| {
        calls.then(|| {
            "the group calls a library by its path with `FfiPlugin`, and a group may load none"
                .to_owned()
        })
    })
}

/// Returns why the file is refused for calling a library by its path anywhere Polars may read.
fn libraries(document: &Document) -> Option<String> {
    let nodes = document
        .groups
        .values()
        .flat_map(|group| &group.nodes)
        .chain(&document.nodes);
    let named = [
        &document.expressions,
        &document.values,
    ]
    .into_iter()
    .flat_map(IndexMap::values)
    .chain(
        document
            .groups
            .values()
            .map(|group| &group.defaults)
            .flat_map(Map::values),
    );
    written(nodes)
        .chain(named)
        .any(calls_library)
        .then(|| {
            "the file calls a library by its path with `FfiPlugin`, and a file may load none"
                .to_owned()
        })
}

/// Returns each part of `nodes` that Polars may read: the args, `enabled` and the values of `with`.
fn written<'a>(nodes: impl IntoIterator<Item = &'a Node>) -> impl Iterator<Item = &'a Value> {
    nodes
        .into_iter()
        .flat_map(|node| {
            [&node.args, &node.enabled]
                .into_iter()
                .chain(node.with.values())
        })
}

/// Checks whether `value` has the key `FfiPlugin`, Polars' own plugin call, at any depth.
fn calls_library(value: &Value) -> bool {
    value
        .get("FfiPlugin")
        .is_some()
        || children(value).any(calls_library)
}
