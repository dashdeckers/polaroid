//! Walks of the graph: up and down from nodes, and the levels in which kept frames are collected.

use std::collections::{BTreeMap, BTreeSet, HashMap};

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

    /// Returns the kept frames above `frames` in levels, each after every kept frame above it.
    pub fn levels(
        &self,
        frames: &[FrameId],
    ) -> Vec<Vec<FrameId>> {
        let frames: Vec<FrameId> = frames
            .iter()
            .filter_map(|frame| self.led(frame).ok())
            .collect();
        let ids: Vec<NodeId> = frames
            .iter()
            .map(|frame| frame.node.clone())
            .collect();
        let upstream = self.upstream(&ids);
        let read: Vec<&FrameId> = upstream
            .iter()
            .flat_map(|id| self.inputs(id))
            .chain(&frames)
            .collect();
        let mut depth: HashMap<&NodeId, usize> = HashMap::new();
        let mut levels: BTreeMap<usize, Vec<FrameId>> = BTreeMap::new();
        for id in &self.order {
            let deepest = self
                .inputs(id)
                .map(|frame| {
                    depth
                        .get(&frame.node)
                        .copied()
                        .unwrap_or(0)
                        + usize::from(
                            self.collect
                                .contains(frame),
                        )
                })
                .max()
                .unwrap_or(0);
            depth.insert(id, deepest);
            for frame in self
                .collect
                .iter()
                .filter(|frame| frame.node == *id && read.contains(frame))
            {
                levels
                    .entry(deepest)
                    .or_default()
                    .push(frame.clone());
            }
        }
        levels
            .into_values()
            .collect()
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
