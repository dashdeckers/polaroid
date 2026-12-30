//! A fragment: nodes with the names they need, which a copy takes and a paste brings.

mod paste;

use indexmap::IndexMap;
use polaroid_core::{Document, FrameId, Group, Name, Node};
use serde::{Deserialize, Serialize};
use serde_json::Value;

pub use self::paste::pasted;
use crate::edit::Around;
use crate::file::names;
use crate::place::List;
use crate::questions::users;
use crate::ui::{corner, moved};

/// Nodes and the entries they name: what a copy takes and a paste brings.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Fragment {
    pub nodes: Vec<Node>,
    /// The frames of these nodes that a run keeps, where they were copied from the file's own.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub keep: Vec<FrameId>,
    #[serde(default, skip_serializing_if = "IndexMap::is_empty")]
    pub expressions: IndexMap<Name, Value>,
    #[serde(default, skip_serializing_if = "IndexMap::is_empty")]
    pub values: IndexMap<Name, Value>,
    #[serde(default, skip_serializing_if = "IndexMap::is_empty")]
    pub groups: IndexMap<Name, Group>,
    /// The list of the open file it was copied from; none if that was another file, as it is for
    /// every fragment read from the disk.
    #[serde(skip)]
    pub from: Option<List>,
}

impl Fragment {
    /// Returns the fragment with its nodes moved so that their top left lies at `x` and `y`.
    pub fn moved_to(
        mut self,
        x: f64,
        y: f64,
    ) -> Fragment {
        if let Some((left, top)) = corner(&self.nodes) {
            for node in &mut self.nodes {
                moved(node, (x - left, y - top));
            }
        }
        self
    }

    /// Checks whether the fragment brings an expression, a value or a group `name`.
    pub fn has(
        &self,
        name: &str,
    ) -> bool {
        self.expressions
            .contains_key(name)
            || self
                .values
                .contains_key(name)
            || self
                .groups
                .contains_key(name)
    }

    /// Returns the fragment as a file like `document`, so that what reads a file reads it.
    pub(crate) fn file(
        &self,
        document: &Document,
    ) -> Document {
        Document {
            polars: document
                .polars
                .clone(),
            directory: document
                .directory
                .clone(),
            nodes: self.nodes.clone(),
            keep: self.keep.clone(),
            expressions: self
                .expressions
                .clone(),
            values: self.values.clone(),
            groups: self.groups.clone(),
            ui: Value::Null,
        }
    }
}

/// Returns the nodes at these places with the names they need, to keep on the clipboard.
pub fn copied(
    document: &Document,
    around: &Around,
    list: &List,
    at: &[usize],
) -> Fragment {
    let nodes = list
        .nodes(document, around)
        .unwrap_or_default()
        .iter()
        .enumerate()
        .filter(|(place, _)| at.contains(place))
        .map(|(_, node)| node.clone())
        .collect();
    let mut part = Document {
        nodes,
        ui: Value::Null,
        ..document.clone()
    };
    part.keep
        .retain(|frame| {
            *list == List::File
                && part
                    .nodes
                    .iter()
                    .any(|node| node.id == frame.node)
        });
    unused(&mut part);
    Fragment {
        nodes: part.nodes,
        keep: part.keep,
        expressions: part.expressions,
        values: part.values,
        groups: part.groups,
        from: Some(list.clone()),
    }
}

/// Takes each name that nothing uses out of `part`, and returns them: a name before those that
/// it alone names.
fn unused(part: &mut Document) -> Vec<Name> {
    let mut gone = Vec::new();
    let next = |part: &Document| {
        names(part)
            .find(|name| users(part, name).is_empty())
            .cloned()
    };
    while let Some(name) = next(part) {
        part.expressions
            .shift_remove(&name);
        part.values
            .shift_remove(&name);
        part.groups
            .shift_remove(&name);
        gone.push(name);
    }
    gone
}
