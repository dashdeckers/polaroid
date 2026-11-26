//! What a kept frame is computed from: the checked nodes above it, their files, the frames kept.

use std::collections::{BTreeSet, HashMap};
use std::slice;
use std::sync::Arc;

use polaroid_core::{Checked, FrameId, NodeId, Pipeline};

use crate::stamp::{Stamp, stamp};

/// The stamps of the files each node reads, by node, shared by every record taken with them.
pub(crate) type Stamps = HashMap<NodeId, Arc<[Stamp]>>;

/// The checked nodes above a frame and the stamps of their files, and the frames kept among them.
pub(crate) struct Above {
    nodes: Vec<Seen>,
    kept: Vec<FrameId>,
}

/// A node as a record holds it: its id, its check, its args as text, and its files' stamps.
struct Seen {
    id: NodeId,
    checked: Checked,
    args: Option<String>,
    stamps: Arc<[Stamp]>,
}

impl Above {
    /// Returns the record of `frame` in `pipeline`, with the stamps of `stamps`.
    pub(crate) fn of(
        pipeline: &Pipeline,
        frame: &FrameId,
        stamps: &Stamps,
    ) -> Above {
        let ids = pipeline.upstream(slice::from_ref(&frame.node));
        let nodes = ids
            .iter()
            .filter_map(|id| {
                let checked = pipeline
                    .node(id)?
                    .clone();
                Some(Seen {
                    id: id.clone(),
                    args: written(&checked),
                    checked,
                    stamps: stamps
                        .get(id)
                        .cloned()
                        .unwrap_or_else(|| Arc::from([])),
                })
            })
            .collect();
        Above {
            nodes,
            kept: kept(pipeline, &ids),
        }
    }

    /// Returns whether `frame` in `pipeline`, with `stamps`, is computed from what this holds.
    pub(crate) fn holds(
        &self,
        pipeline: &Pipeline,
        frame: &FrameId,
        stamps: &Stamps,
    ) -> bool {
        let ids = pipeline.upstream(slice::from_ref(&frame.node));
        ids.len() == self.nodes.len()
            && ids
                .iter()
                .zip(&self.nodes)
                .all(|(id, seen)| {
                    seen.id == *id
                        && pipeline
                            .node(id)
                            .is_some_and(|checked| {
                                *checked == seen.checked && written(checked) == seen.args
                            })
                        && stamps
                            .get(id)
                            .is_some_and(|stamps| *stamps == seen.stamps)
                })
            && kept(pipeline, &ids) == self.kept
    }
}

/// Returns the stamps of the files each node of `ids` reads, taken now.
pub(crate) fn stamps(
    pipeline: &Pipeline,
    ids: &BTreeSet<NodeId>,
) -> Stamps {
    ids.iter()
        .map(|id| {
            let reads = pipeline
                .block(id)
                .map(|block| block.reads())
                .unwrap_or_default();
            let stamps = reads
                .iter()
                .map(|(source, glob)| stamp(pipeline.pipeline_directory(), source, *glob))
                .collect();
            (id.clone(), stamps)
        })
        .collect()
}

/// Returns the args of `checked` as text, whose keys keep their order, which a block may read.
fn written(checked: &Checked) -> Option<String> {
    checked
        .args
        .as_ref()
        .map(ToString::to_string)
}

/// Returns the frames the file keeps whose nodes are among `ids`.
fn kept(
    pipeline: &Pipeline,
    ids: &BTreeSet<NodeId>,
) -> Vec<FrameId> {
    pipeline
        .kept()
        .iter()
        .filter(|kept| ids.contains(&kept.node))
        .cloned()
        .collect()
}
