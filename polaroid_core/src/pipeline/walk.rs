//! Walks of the graph: what nodes read however far up, and what reads them however far down.

use std::collections::{BTreeSet, HashMap};

use super::Pipeline;
use crate::id::{FrameId, NodeId};

impl Pipeline {
    /// Returns `ids` and all they read, however far up; ids of no node are left out.
    pub fn upstream(
        &self,
        ids: &[NodeId],
    ) -> BTreeSet<NodeId> {
        self.reach(ids, |id| {
            self.inputs(id)
                .map(|frame| &frame.node)
                .collect()
        })
    }

    /// Returns `ids` and all that reads them, however far down.
    pub fn downstream(
        &self,
        ids: &[NodeId],
    ) -> BTreeSet<NodeId> {
        let mut readers: HashMap<&NodeId, Vec<&NodeId>> = HashMap::new();
        for (id, node) in &self.nodes {
            for frame in node
                .inputs
                .iter()
                .flatten()
            {
                readers
                    .entry(&frame.node)
                    .or_default()
                    .push(id);
            }
        }
        self.reach(ids, |id| {
            readers
                .get(id)
                .cloned()
                .unwrap_or_default()
        })
    }

    /// Returns the frames the node `id` reads; none for an id that is no node.
    pub(super) fn inputs(
        &self,
        id: &NodeId,
    ) -> impl Iterator<Item = &FrameId> {
        self.nodes
            .get(id)
            .into_iter()
            .flat_map(|node| &node.inputs)
            .flatten()
    }

    /// Returns the nodes of `ids` and every node that `next` leads to from them, however far.
    pub(super) fn reach<'a>(
        &'a self,
        ids: &[NodeId],
        next: impl Fn(&NodeId) -> Vec<&'a NodeId>,
    ) -> BTreeSet<NodeId> {
        let mut found: BTreeSet<NodeId> = ids
            .iter()
            .filter(|id| {
                self.nodes
                    .contains_key(*id)
            })
            .cloned()
            .collect();
        let mut todo: Vec<NodeId> = found
            .iter()
            .cloned()
            .collect();
        while let Some(id) = todo.pop() {
            for next in next(&id) {
                if self
                    .nodes
                    .contains_key(next)
                    && found.insert(next.clone())
                {
                    todo.push(next.clone());
                }
            }
        }
        found
    }
}
