//! Where a node stands, and a place in a node or in the file.

use std::fmt;

use polaroid_core::{Document, Name, Node, Pointer};
use serde::{Deserialize, Serialize};

use crate::edit::Around;

/// A list of nodes: the file's own, a group's, or a group a plugin brings, which no edit changes.
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum List {
    #[default]
    File,
    Group(Name),
    Library(Name),
}

/// A node by where it stands: its list, and its place in that list.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Spot {
    pub list: List,
    pub at: usize,
}

/// A place in the file: what it is in, and a pointer into that as the file writes it.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Place {
    pub root: Root,
    pub at: Pointer,
}

/// What a place is in.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Root {
    /// A node: its `args`, its `with`, an input, `enabled`, or what the editor keeps in `ui`.
    Node(Spot),
    /// The file: an expression, a value, a group, the directory, its Polars, or its `ui`.
    File,
}

impl Place {
    /// Returns the entry of the file the place is in, which an entry does not name: for a node of
    /// a group, that group.
    pub fn entry(&self) -> Option<String> {
        match &self.root {
            Root::File => self
                .at
                .keys()
                .nth(1),
            Root::Node(Spot {
                list: List::Group(name),
                ..
            }) => Some(name.to_string()),
            Root::Node(_) => None,
        }
    }
}

impl List {
    /// Returns the nodes of the list, or none where neither the file nor a plugin has it.
    pub fn nodes<'a>(
        &self,
        document: &'a Document,
        around: &'a Around,
    ) -> Option<&'a [Node]> {
        match self {
            List::Library(name) => around
                .groups
                .get(name)
                .map(|group| {
                    group
                        .nodes
                        .as_slice()
                }),
            own => own.own(document),
        }
    }

    /// Checks whether the nodes of the list are the file's to change: a plugin's group is not.
    pub fn is_own(&self) -> bool {
        !matches!(self, List::Library(_))
    }

    /// Returns the nodes of the list where the file has it; a plugin's group is none of its own.
    pub(crate) fn own<'a>(
        &self,
        document: &'a Document,
    ) -> Option<&'a [Node]> {
        match self {
            List::File => Some(&document.nodes),
            List::Group(name) => document
                .groups
                .get(name)
                .map(|group| {
                    group
                        .nodes
                        .as_slice()
                }),
            List::Library(_) => None,
        }
    }

    /// Returns the spot after the last node of the list, which the next one added takes.
    pub fn end(
        &self,
        document: &Document,
    ) -> Spot {
        Spot {
            list: self.clone(),
            at: self
                .own(document)
                .map_or(0, <[Node]>::len),
        }
    }

    /// Returns the nodes of the list to change, or why no edit changes them.
    pub(crate) fn nodes_mut<'a>(
        &self,
        document: &'a mut Document,
    ) -> Result<&'a mut Vec<Node>, String> {
        match self {
            List::File => Ok(&mut document.nodes),
            List::Group(name) => document
                .groups
                .get_mut(name)
                .map(|group| &mut group.nodes)
                .ok_or_else(|| format!("the file has no group `{name}`")),
            List::Library(_) => Err(format!("{self} is not the file's to change")),
        }
    }
}

impl Spot {
    /// Returns the node that stands there, if one does.
    pub fn node<'a>(
        &self,
        document: &'a Document,
        around: &'a Around,
    ) -> Option<&'a Node> {
        self.list
            .nodes(document, around)?
            .get(self.at)
    }

    /// Returns the node that stands there to change, or why no edit changes it.
    pub(crate) fn node_mut<'a>(
        &self,
        document: &'a mut Document,
    ) -> Result<&'a mut Node, String> {
        self.list
            .nodes_mut(document)?
            .get_mut(self.at)
            .ok_or_else(|| format!("{} has no node {}", self.list, self.at))
    }
}

impl fmt::Display for List {
    /// Writes the list as a sentence names it: `the file`, or the group by its name.
    fn fmt(
        &self,
        f: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        match self {
            List::File => f.write_str("the file"),
            List::Group(name) => write!(f, "the group `{name}`"),
            List::Library(name) => write!(f, "the group `{name}` of a plugin"),
        }
    }
}
