//! Unfolding: each use followed by the nodes of its group, with paths as ids and wires led to them.

mod misused;

use recursive::recursive;

use super::flat::{Flat, Found, Kind, Read, Wire, group, sees, whole};
use super::why::{no_node, wired};
use crate::document::{Document, Group, Node};
use crate::fault::{Fault, Stage};
use crate::id::{FrameId, Name, NodeId};
use crate::registry::{Registry, plugin_and_group};

/// A file with its groups unfolded: its nodes, their faults, and the frames the file keeps.
pub(super) struct Unfolded<'a> {
    pub(super) nodes: Vec<Flat<'a>>,
    pub(super) faults: Found,
    pub(super) keep: Vec<FrameId>,
    document: &'a Document,
    registry: &'a Registry,
    /// The groups being unfolded, outermost first.
    way: Vec<&'a Name>,
}

/// Returns the nodes of `document`, each use followed by the nodes of its group or plugin's group.
pub(super) fn unfold<'a>(
    document: &'a Document,
    registry: &'a Registry,
) -> Unfolded<'a> {
    let mut unfolded = Unfolded {
        nodes: Vec::new(),
        faults: Found::new(),
        keep: Vec::new(),
        document,
        registry,
        way: Vec::new(),
    };
    unfolded.walk(&document.nodes, None, None, &[]);
    unfolded.keep = document
        .keep
        .iter()
        .map(|frame| {
            unfolded
                .lead(&document.nodes, None, frame)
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
        let kind = group(&stored.block, self.sees(), self.registry)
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
            sees: self.sees(),
            inputs,
        };
        (flat, why.or(nowhere))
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
        let written = FrameId::new(node.clone(), &wire.output);
        let frame = match output {
            Some(output) => FrameId::new(node.join(&output.id), "frame"),
            None => written.clone(),
        };
        Wire::Path(Read { frame, written })
    }

    /// Returns the group that `stored` uses, unless it is being unfolded or is refused whole.
    fn unfolded(
        &self,
        stored: &Node,
    ) -> Option<(&'a Name, &'a Group)> {
        group(&stored.block, self.sees(), self.registry).filter(|(name, group)| {
            !self
                .way
                .contains(name)
                && whole(name, group).is_none()
        })
    }

    /// Returns the document whose names the list being unfolded sees, by `sees`.
    fn sees(&self) -> &'a Document {
        let in_plugin = self
            .way
            .last()
            .is_some_and(|name| plugin_and_group(name.as_str()).is_some());
        sees(self.document, in_plugin)
    }
}
