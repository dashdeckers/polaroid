//! What a file has: its lists of nodes, and the names of its expressions, values and groups.

use std::iter::once;

use polaroid_core::{Document, Name, Node};

use crate::place::List;

/// Returns each list of the file with its nodes: the file's own, then each group's.
pub(crate) fn lists(document: &Document) -> impl Iterator<Item = (List, &[Node])> {
    let groups = document
        .groups
        .iter()
        .map(|(name, group)| {
            (
                List::Group(name.clone()),
                group
                    .nodes
                    .as_slice(),
            )
        });
    once((
        List::File,
        document
            .nodes
            .as_slice(),
    ))
    .chain(groups)
}

/// Returns the names of the expressions, the values and the groups of `document`.
pub(crate) fn names(document: &Document) -> impl Iterator<Item = &Name> {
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

/// Checks whether the file has an expression, a value or a group called `name`.
pub(crate) fn has(
    document: &Document,
    name: &str,
) -> bool {
    names(document).any(|own| own.as_str() == name)
}
