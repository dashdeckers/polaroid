//! The keys of cards: a number for each node, which stays its own whatever its id becomes.

use std::collections::HashMap;
use std::iter;

use polaroid_core::{Document, FrameId};
use polaroid_edit::{Came, List, Spot};

use crate::{Canvas, Told};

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
        Keys::default().anew(document)
    }

    /// Returns a fresh key for every node of `document`, none of which is one of these.
    pub fn anew(
        &self,
        document: &Document,
    ) -> Keys {
        let groups = document
            .groups
            .iter()
            .map(|(name, group)| (List::Group(name.clone()), &group.nodes));
        let mut keys = Keys {
            next: self.next,
            ..Keys::default()
        };
        for (list, nodes) in iter::once((List::File, &document.nodes)).chain(groups) {
            keys.know(&list, nodes.len());
        }
        keys
    }

    /// Gives each of the `len` nodes of `list` a fresh key, where the list has none: as a group
    /// a plugin brings, which no edit tells of.
    pub fn know(
        &mut self,
        list: &List,
        len: usize,
    ) {
        if !self
            .of
            .contains_key(list)
        {
            let fresh = (self.next..)
                .take(len)
                .map(Key);
            self.of
                .insert(list.clone(), fresh.collect());
            self.next += len as u64;
        }
    }

    /// Follows an edit: a node that stayed or moved keeps its key, and a new one gets a fresh key.
    pub fn follow(
        &mut self,
        came: &Came,
    ) {
        let mut next = self.next;
        let mut key = |stood: &Option<Spot>| {
            let kept = stood
                .as_ref()
                .and_then(|spot| {
                    self.of(&spot.list)
                        .get(spot.at)
                });
            kept.copied()
                .unwrap_or_else(|| {
                    next += 1;
                    Key(next - 1)
                })
        };
        // every list is read as it stood before any is replaced
        let followed: Vec<(List, Vec<Key>)> = came
            .nodes
            .iter()
            .map(|(list, stood)| {
                let keys = stood
                    .iter()
                    .map(&mut key);
                (list.clone(), keys.collect())
            })
            .collect();
        self.next = next;
        self.of
            .extend(followed);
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

    /// Returns where the node of each key stands.
    pub fn spots(&self) -> HashMap<Key, Spot> {
        let spots = self
            .of
            .iter()
            .flat_map(|(list, keys)| {
                let spot = move |at| Spot {
                    list: list.clone(),
                    at,
                };
                keys.iter()
                    .copied()
                    .zip((0..).map(spot))
            });
        spots.collect()
    }

    /// Returns `frame` by what stays when a node is renamed: the key of each card on the way to its
    /// node, of the node itself last, and the output.
    pub(crate) fn tick(
        &self,
        document: &Document,
        told: &Told,
        frame: &FrameId,
    ) -> Option<(Vec<Key>, String)> {
        let mut canvas = Canvas::File;
        let key = |id: &str| {
            let (list, nodes) = canvas.nodes(document, told.known.as_ref())?;
            let at = nodes
                .iter()
                .position(|node| node.id.as_str() == id)?;
            canvas = Canvas::Inside(canvas.path(&id.into())?);
            self.of(&list)
                .get(at)
                .copied()
        };
        let way: Option<Vec<Key>> = frame
            .node
            .as_str()
            .split('/')
            .map(key)
            .collect();
        Some((way?, frame.output.clone()))
    }
}
