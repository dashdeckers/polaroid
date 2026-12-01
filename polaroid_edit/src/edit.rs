//! An edit, what surrounds the file it is made in, and what it made.

use std::collections::{HashMap, HashSet};

use indexmap::IndexMap;
use polaroid_core::{Document, Group, Name};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::place::{List, Place, Spot};

/// One change of the file.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Edit {
    /// Puts a value at a place, or takes out what is there.
    Put(Place, Option<Value>),
    /// Several edits as one, each made on what the one before left: all are made, or none.
    All(Vec<Edit>),
}

/// What an edit made: the file after it, and where its nodes and names came from.
#[derive(Clone, Debug, PartialEq)]
pub struct Applied {
    pub document: Document,
    pub came: Came,
}

/// For each list an edit changed, where each node now in it stood before; and the names renamed.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Came {
    pub nodes: HashMap<List, Vec<Option<Spot>>>,
    pub names: Vec<(Name, Name)>,
}

/// What surrounds the file: the names blocks have, and the groups plugins bring.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Around {
    pub blocks: HashSet<String>,
    pub groups: IndexMap<Name, Group>,
}

impl Edit {
    /// Returns the place a `Put` puts at, or the first of an `All`, so undo joins a scrub.
    pub fn place(&self) -> Option<&Place> {
        match self {
            Edit::Put(place, _) => Some(place),
            Edit::All(edits) => edits
                .iter()
                .find_map(Edit::place),
        }
    }

    /// Checks whether the edit changes `ui` alone, which no check reads.
    pub fn is_ui_alone(&self) -> bool {
        match self {
            Edit::Put(place, _) => place
                .at
                .keys()
                .next()
                .is_some_and(|field| field == "ui"),
            Edit::All(edits) => edits
                .iter()
                .all(Edit::is_ui_alone),
        }
    }
}

impl Came {
    /// Returns where the node now at `spot` stood before the edit, or none if the edit made it.
    pub fn before(
        &self,
        spot: &Spot,
    ) -> Option<Spot> {
        match self
            .nodes
            .get(&spot.list)
        {
            Some(came) => came
                .get(spot.at)
                .cloned()
                .flatten(),
            None => Some(spot.clone()),
        }
    }

    /// Returns what this and then `next` made together, as one edit would say it.
    pub(crate) fn then(
        mut self,
        next: Came,
    ) -> Came {
        let nodes: Vec<(List, Vec<Option<Spot>>)> = next
            .nodes
            .into_iter()
            .map(|(list, came)| {
                let came = came
                    .iter()
                    .map(|spot| self.before(spot.as_ref()?))
                    .collect();
                (list, came)
            })
            .collect();
        self.nodes
            .extend(nodes);
        self.names
            .extend(next.names);
        self
    }
}
