//! The faults of the whole file: version, ids, `keep`, names, libraries, directory, expressions.

use std::collections::HashSet;
use std::iter::once;

use indexmap::IndexMap;
use polars::VERSION;
use serde_json::{Map, Value};

use super::path;
use crate::document::{Document, Node};
use crate::fault::{Fault, Stage};
use crate::id::{Name, NodeId};
use crate::names::{children, unread};
use crate::registry::plugin_and_group;

impl Document {
    /// Returns the first fault of the file as a whole, where `is_block` knows a block by its name.
    pub fn refused(
        &self,
        is_block: impl Fn(&str) -> bool,
    ) -> Option<Fault> {
        let names = self
            .expressions
            .keys()
            .chain(self.values.keys())
            .chain(self.groups.keys());
        version(self)
            .or_else(|| ids(self))
            .or_else(|| keep(self))
            .or_else(|| Name::refused(names))
            .or_else(|| taken(self, is_block))
            .or_else(|| libraries(self))
            .map(|why| Fault::new(Stage::File, why))
    }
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

/// Returns why a frame in `keep` is refused: it names no node of the file, or it is there twice.
fn keep(document: &Document) -> Option<String> {
    let mut seen = HashSet::new();
    document
        .keep
        .iter()
        .find_map(|frame| {
            let is_named = document
                .nodes
                .iter()
                .any(|node| node.id == frame.node);
            match is_named {
                false => Some(format!("'{frame}' in `keep` names no node of the file")),
                true => (!seen.insert(frame)).then(|| format!("'{frame}' is in `keep` twice")),
            }
        })
}

/// Returns why a group is refused for having the name of a block, or a `.` in its name.
fn taken(
    document: &Document,
    is_block: impl Fn(&str) -> bool,
) -> Option<String> {
    document
        .groups
        .keys()
        .find_map(|name| {
            let dotted = plugin_and_group(name.as_str()).map(|_| {
                format!("the group `{name}` has a `.`, which only a group of a plugin has")
            });
            is_block(name.as_str())
                .then(|| format!("the group `{name}` has the name of a block"))
                .or(dotted)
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
pub(super) fn written<'a>(
    nodes: impl IntoIterator<Item = &'a Node>
) -> impl Iterator<Item = &'a Value> {
    nodes
        .into_iter()
        .flat_map(|node| {
            [&node.args, &node.enabled]
                .into_iter()
                .chain(node.with.values())
        })
}

/// Checks whether `value` has the key `FfiPlugin`, Polars' own plugin call, at any depth.
pub(super) fn calls_library(value: &Value) -> bool {
    value
        .get("FfiPlugin")
        .is_some()
        || children(value).any(calls_library)
}
