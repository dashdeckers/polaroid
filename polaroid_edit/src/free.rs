//! Ids and names that are free: no node of a list has the id, nothing of the file has the name.

use std::collections::{HashMap, HashSet};

use polaroid_core::{Document, Name, Node, NodeId};

use crate::edit::Around;
use crate::file::has;
use crate::place::List;

/// Returns an id no node of `list` has: `limit_1`, `limit_2`, …
pub fn free_id(
    document: &Document,
    list: &List,
    stem: &str,
) -> NodeId {
    let nodes = list
        .own(document)
        .unwrap_or_default();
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
    free_but(document, around, stem, &[])
}

/// Returns a name no expression, value, group or block has, and that is none of `but`, which
/// one edit is about to give.
pub(crate) fn free_but(
    document: &Document,
    around: &Around,
    stem: &str,
    but: &[Name],
) -> Name {
    let is_taken = |name: &str| {
        has(document, name)
            || but
                .iter()
                .any(|taken| taken.as_str() == name)
            || around
                .groups
                .contains_key(name)
            || around
                .blocks
                .contains_key(name)
    };
    free(stem, is_taken)
        .as_str()
        .into()
}

/// Returns the id each of `inner` takes among `nodes`: its own, numbered where it is taken.
pub(crate) fn fresh<'a>(
    inner: impl IntoIterator<Item = &'a Node>,
    nodes: &[Node],
) -> HashMap<&'a NodeId, NodeId> {
    let mut taken: HashSet<String> = nodes
        .iter()
        .map(|node| node.id.to_string())
        .collect();
    let mut id = |node: &'a Node| {
        let id = free(node.id.as_str(), |id| taken.contains(id));
        taken.insert(id.clone());
        (&node.id, NodeId::from(id.as_str()))
    };
    inner
        .into_iter()
        .map(&mut id)
        .collect()
}

/// Returns `stem`, or the first of `stem_2`, `stem_3`, … where `is_taken` knows it.
pub(crate) fn free(
    stem: &str,
    is_taken: impl Fn(&str) -> bool,
) -> String {
    match is_taken(stem) {
        true => numbered(stem, 2, is_taken),
        false => stem.to_owned(),
    }
}

/// Returns the first of `stem_n`, with `n` from `from` on, that `is_taken` does not know.
pub(crate) fn numbered(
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
