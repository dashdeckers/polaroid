//! An edit, what surrounds the file it is made in, and what it made.

use std::collections::HashMap;

use indexmap::IndexMap;
use polaroid_core::{Document, FrameId, Group, Name, Node, NodeId};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::changed::Changed;
use crate::place::{List, Place, Spot};

/// One change of the file.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Edit {
    /// Puts a value at a place, or takes out what is there.
    Put(Place, Option<Value>),
    /// Adds nodes to the end of a list; a group of that name is made if there is none.
    Add(List, Vec<Node>),
    /// Removes the nodes at these places of a list; a step of one input hands on what it read, and
    /// what read another is unwired.
    Remove(List, Vec<usize>),
    /// Keeps a frame of the file, which a run collects whole first, or lets it go.
    Keep(FrameId, bool),
    /// Gives a node another id, in every wire and kept frame that names it.
    RenameNode(Spot, NodeId),
    /// Gives an expression, a value or a group another name, everywhere it is named.
    RenameName(Name, Name),
    /// Moves an expression, a value or a group to another place in its list of the file.
    Order(Name, usize),
    /// Makes a group of nodes and puts a card of that group where they were.
    Group(List, Vec<usize>, Name),
    /// Puts the nodes of a group card's group where the card was, their holes filled in.
    Ungroup(Spot),
    /// Several edits as one, each made on what the one before left: all are made, or none.
    All(Vec<Edit>),
}

/// What an edit made: the file after it, where its nodes and names came from, and what it changed.
#[derive(Clone, Debug, PartialEq)]
pub struct Applied {
    pub document: Document,
    pub came: Came,
    pub changed: Changed,
}

/// For each list an edit changed, where each node now in it stood before; and the names renamed.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Came {
    pub nodes: HashMap<List, Vec<Option<Spot>>>,
    pub names: Vec<(Name, Name)>,
}

/// What surrounds the file: the blocks by name, each with the names of its outputs, and the
/// groups plugins bring.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Around {
    pub blocks: HashMap<String, Vec<String>>,
    pub groups: IndexMap<Name, Group>,
}

impl Around {
    /// Returns the group `name` of the file, or else the one a plugin brings.
    pub fn group<'a>(
        &'a self,
        document: &'a Document,
        name: &str,
    ) -> Option<&'a Group> {
        document
            .groups
            .get(name)
            .or_else(|| {
                self.groups
                    .get(name)
            })
    }
}

impl Edit {
    /// Returns the place a `Put` puts at, or the first of an `All`, so undo joins a scrub.
    pub fn place(&self) -> Option<&Place> {
        match self {
            Edit::Put(place, _) => Some(place),
            Edit::All(edits) => edits
                .iter()
                .find_map(Edit::place),
            _ => None,
        }
    }
}

impl Came {
    /// Returns what an edit made that left `list` with the nodes that stood at `from`, new at none.
    pub(crate) fn of(
        list: &List,
        from: impl IntoIterator<Item = Option<usize>>,
    ) -> Came {
        Came::from(list, list, from)
    }

    /// Returns what an edit made that left `list` with the nodes that stood at `from` of `stood`.
    pub(crate) fn from(
        list: &List,
        stood: &List,
        from: impl IntoIterator<Item = Option<usize>>,
    ) -> Came {
        let spot = |at| Spot {
            list: stood.clone(),
            at,
        };
        let came = from
            .into_iter()
            .map(|at| at.map(spot))
            .collect();
        Came {
            nodes: HashMap::from([(list.clone(), came)]),
            names: Vec::new(),
        }
    }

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

    /// Returns the name that the thing now called `name` had before the edit.
    pub fn was(
        &self,
        name: &Name,
    ) -> Name {
        let before = |now: Name, (from, to): &(Name, Name)| match now == *to {
            true => from.clone(),
            false => now,
        };
        self.names
            .iter()
            .rev()
            .fold(name.clone(), before)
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
