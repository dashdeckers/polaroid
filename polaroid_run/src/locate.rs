//! Finding the node that failed: each node above what was asked collected alone, its rows dropped.

use std::collections::HashSet;

use polaroid_core::{Fault, FrameId, NodeId, Pipeline};
use polars::prelude::*;

use crate::stream::{polars, streamed};

/// Returns the fault of the first node, in order, whose frames fail when collected alone.
pub fn locate(
    pipeline: &Pipeline,
    frames: &[FrameId],
    writers: &[NodeId],
) -> Option<Fault> {
    let mut asked: Vec<FrameId> = frames
        .iter()
        .filter_map(|frame| {
            pipeline
                .led(frame)
                .ok()
        })
        .chain(
            pipeline
                .writes()
                .filter(|writing| writers.contains(&writing.frame.node))
                .map(|writing| writing.frame),
        )
        .collect();
    let ids: Vec<NodeId> = asked
        .iter()
        .map(|frame| frame.node.clone())
        .collect();
    let above = pipeline.upstream(&ids);
    asked.extend(
        above
            .iter()
            .filter_map(|id| pipeline.node(id))
            .flat_map(|node| {
                node.inputs
                    .iter()
                    .flatten()
                    .cloned()
            }),
    );
    let mut seen = HashSet::new();
    asked.retain(|frame| seen.insert(frame.clone()));
    let plans = pipeline.plans(&asked);
    pipeline
        .order()
        .iter()
        .filter(|id| above.contains(*id))
        .find_map(|id| {
            asked
                .iter()
                .zip(&plans)
                .filter(|(frame, _)| &frame.node == id)
                .find_map(|(_, plan)| dropped(plan))
                .map(|fault| Fault {
                    node: Some(id.clone()),
                    ..fault
                })
        })
}

/// Runs `plan` to its end, dropping every batch, and returns its fault if it fails.
fn dropped(plan: &Result<LazyFrame, Fault>) -> Option<Fault> {
    let drop = PlanCallback::new(|_: DataFrame| Ok(false));
    let plan = plan
        .clone()
        .and_then(|plan| {
            plan.sink_batches(drop, false, None)
                .map_err(polars)
        });
    match plan {
        Ok(plan) => streamed(vec![plan]).err(),
        Err(fault) => Some(fault),
    }
}
