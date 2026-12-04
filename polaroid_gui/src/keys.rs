//! The keys of cards: a number for each node, which stays its own whatever its id becomes.

use std::collections::HashMap;
use std::iter;

use polaroid_core::Document;
use polaroid_edit::List;

/// A card's own number: given when its node is first seen, never changed, never used twice.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Key(u64);

/// The key of every node, list by list, in the order the nodes stand.
#[derive(Clone, Debug, Default)]
pub struct Keys {
    of: HashMap<List, Vec<Key>>,
    next: u64,
}

impl Keys {
    /// Returns a fresh key for every node of `document`: the file's own, then each group's.
    pub fn new(document: &Document) -> Keys {
        let groups = document
            .groups
            .iter()
            .map(|(name, group)| (List::Group(name.clone()), &group.nodes));
        let mut keys = Keys::default();
        for (list, nodes) in iter::once((List::File, &document.nodes)).chain(groups) {
            let fresh = (keys.next..)
                .take(nodes.len())
                .map(Key);
            keys.of
                .insert(list, fresh.collect());
            keys.next += nodes.len() as u64;
        }
        keys
    }

    /// Returns the keys of the nodes of `list`, in the order the nodes stand.
    pub fn of(
        &self,
        list: &List,
    ) -> &[Key] {
        self.of
            .get(list)
            .map_or(&[], Vec::as_slice)
    }
}
