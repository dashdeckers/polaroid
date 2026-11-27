//! What a kept frame is computed from: the checked nodes above it, their files, the frames kept.

use std::collections::{BTreeSet, HashMap};
use std::slice;
use std::sync::Arc;

use polaroid_core::{Checked, FrameId, NodeId, Pipeline};

use crate::stamp::{Stamp, stamp};

/// Each node a preview reads as it is now, by node; one with a file modified just now is left out.
pub(crate) type Now = HashMap<NodeId, Arc<Seen>>;

/// A node as a record holds it: its check, its args as written text, and its files' stamps.
#[derive(PartialEq)]
pub(crate) struct Seen {
    checked: Checked,
    args: Option<String>,
    stamps: Vec<Stamp>,
}

/// The nodes above a kept frame as they were before its collect, and the frames kept among them.
#[derive(PartialEq)]
pub(crate) struct Above {
    nodes: Vec<(NodeId, Arc<Seen>)>,
    kept: Vec<FrameId>,
}

impl Above {
    /// Returns the record of `frame` in `pipeline` as `now` has it, none where a node is left out.
    pub(crate) fn of(
        pipeline: &Pipeline,
        frame: &FrameId,
        now: &Now,
    ) -> Option<Above> {
        let ids = pipeline.upstream(slice::from_ref(&frame.node));
        let kept = pipeline
            .kept()
            .iter()
            .filter(|kept| ids.contains(&kept.node))
            .cloned()
            .collect();
        let nodes = ids
            .into_iter()
            .map(|id| {
                let seen = now
                    .get(&id)?
                    .clone();
                Some((id, seen))
            })
            .collect::<Option<_>>()?;
        Some(Above { nodes, kept })
    }
}

/// Returns each node of `ids` as `pipeline` has it, its args written once and its files stamped.
pub(crate) fn seen(
    pipeline: &Pipeline,
    ids: &BTreeSet<NodeId>,
) -> Now {
    ids.iter()
        .filter_map(|id| {
            let mut checked = pipeline
                .node(id)?
                .clone();
            let args = checked
                .args
                .take()
                .map(|args| args.to_string());
            let stamps = pipeline
                .block(id)
                .map(|block| block.reads())
                .unwrap_or_default()
                .iter()
                .map(|(source, glob)| {
                    stamp(pipeline.pipeline_directory(), source, *glob).transpose()
                })
                .collect::<Option<_>>()?;
            let seen = Seen {
                checked,
                args,
                stamps,
            };
            Some((id.clone(), Arc::new(seen)))
        })
        .collect()
}
