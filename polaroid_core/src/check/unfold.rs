//! Unfolding: each use followed by the nodes of its group, with paths as ids and wires led to them.

use recursive::recursive;

use super::flat::{Flat, Found, Kind, Wire};
use super::why::{no_node, too_many, wired};
use crate::document::{Document, Group, Node};
use crate::fault::{Fault, Stage};
use crate::id::{FrameId, Name, NodeId};
use crate::names::circle;

/// A file with its groups unfolded: its nodes, their faults, and the outputs of the file.
pub(super) struct Unfolded<'a> {
    pub(super) nodes: Vec<Flat<'a>>,
    pub(super) faults: Found,
    pub(super) outputs: Vec<FrameId>,
    document: &'a Document,
    /// The groups being unfolded, outermost first.
    way: Vec<&'a Name>,
}

/// Returns the nodes of `document`, each use followed by the nodes of its group.
pub(super) fn unfold(document: &Document) -> Unfolded<'_> {
    let mut unfolded = Unfolded {
        nodes: Vec::new(),
        faults: Found::new(),
        outputs: Vec::new(),
        document,
        way: Vec::new(),
    };
    unfolded.walk(&document.nodes, None, None, &[]);
    unfolded.outputs = document
        .outputs
        .iter()
        .map(|output| {
            unfolded
                .lead(&document.nodes, None, output)
                .frame()
                .clone()
        })
        .collect();
    unfolded
}

impl<'a> Unfolded<'a> {
    /// Adds the nodes of `list` under the use `prefix` at `parent`, each use followed by its group.
    #[recursive]
    fn walk(
        &mut self,
        list: &'a [Node],
        prefix: Option<&NodeId>,
        parent: Option<usize>,
        given: &[Option<Wire>],
    ) {
        let mut given = given
            .iter()
            .cloned();
        for stored in list {
            let id = prefix.map_or_else(|| stored.id.clone(), |prefix| prefix.join(&stored.id));
            let wires: Vec<Option<Wire>> = stored
                .inputs
                .iter()
                .map(|wire| {
                    wire.as_ref()
                        .map(|wire| self.lead(list, prefix, wire))
                })
                .collect();
            let (flat, why) = self.flat(id.clone(), parent, stored, &wires, &mut given);
            let at = self.nodes.len();
            let fault = why.map(|why| (at, Fault::new(Stage::Graph, why)));
            self.faults
                .extend(fault);
            self.nodes
                .push(flat);
            if let Some((name, group)) = self.unfolded(stored) {
                self.way.push(name);
                self.walk(&group.nodes, Some(&id), Some(at), &wires);
                self.way.pop();
            }
        }
    }

    /// Makes the flat node of `stored` and its fault; an `input` node reads the next of `given`.
    fn flat(
        &self,
        id: NodeId,
        parent: Option<usize>,
        stored: &'a Node,
        wires: &[Option<Wire>],
        given: &mut impl Iterator<Item = Option<Wire>>,
    ) -> (Flat<'a>, Option<String>) {
        let kind = self
            .group(&stored.block)
            .map_or(Kind::Block, |(name, group)| Kind::Use(name, group));
        let (inputs, why) = match kind {
            Kind::Use(name, group) => (Vec::new(), self.misused(name, group, stored)),
            Kind::Block if stored.block == "input" => (
                vec![
                    given
                        .next()
                        .flatten(),
                ],
                wired(stored),
            ),
            Kind::Block => (wires.to_vec(), None),
        };
        let nowhere = inputs
            .iter()
            .flatten()
            .find_map(|wire| match wire {
                Wire::Nowhere(frame) => Some(no_node(frame)),
                Wire::Path(_) => None,
            });
        let flat = Flat {
            id,
            stored,
            kind,
            parent,
            inputs,
        };
        (flat, why.or(nowhere))
    }

    /// Returns why a use of the group `name` is refused: too many wires, or a circle.
    fn misused(
        &self,
        name: &Name,
        group: &Group,
        node: &Node,
    ) -> Option<String> {
        let takes = group
            .nodes
            .iter()
            .filter(|inner| inner.block == "input")
            .count();
        let given = node.inputs.len();
        let on_way = self
            .way
            .iter()
            .skip_while(|on| **on != name);
        let circle = self
            .way
            .contains(&name)
            .then(|| circle(on_way.chain([&name])));
        (given > takes)
            .then(|| too_many(name.as_str(), takes, given))
            .or(circle)
    }

    /// Returns `wire` by its path; a wire to an output of a use reads that `output` node.
    fn lead(
        &self,
        list: &[Node],
        prefix: Option<&NodeId>,
        wire: &FrameId,
    ) -> Wire {
        if wire
            .node
            .as_str()
            .contains('/')
        {
            return Wire::Nowhere(wire.clone());
        }
        let node = prefix.map_or_else(|| wire.node.clone(), |prefix| prefix.join(&wire.node));
        let output = list
            .iter()
            .find(|stored| stored.id == wire.node)
            .and_then(|stored| self.unfolded(stored))
            .and_then(|(_, group)| {
                group
                    .nodes
                    .iter()
                    .find(|inner| inner.block == "output" && inner.id.as_str() == wire.output)
            });
        Wire::Path(match output {
            Some(output) => FrameId::new(node.join(&output.id), "frame"),
            None => FrameId::new(node, &wire.output),
        })
    }

    /// Returns the group that `stored` uses, unless that group is already being unfolded.
    fn unfolded(
        &self,
        stored: &Node,
    ) -> Option<(&'a Name, &'a Group)> {
        self.group(&stored.block)
            .filter(|(name, _)| {
                !self
                    .way
                    .contains(name)
            })
    }

    /// Returns the group named `block`, if the file has one.
    fn group(
        &self,
        block: &str,
    ) -> Option<(&'a Name, &'a Group)> {
        self.document
            .groups
            .get_key_value(block)
    }
}
