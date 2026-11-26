//! Finding the node that failed: each node above what was asked run alone, on the kept rows.

use std::collections::{HashMap, HashSet};
use std::{iter, slice};

use polaroid_core::{Fault, FrameId, NodeId, Pipeline};
use polars::prelude::*;

use crate::run::checked;
use crate::stream::{polars, streamed};

/// Returns the fault of the first node, in order, whose frames fail alone, on the kept rows.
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
    let mut kept = HashMap::new();
    for id in pipeline
        .order()
        .iter()
        .filter(|id| above.contains(*id))
    {
        let outputs: Vec<FrameId> = asked
            .iter()
            .filter(|frame| &frame.node == id)
            .cloned()
            .collect();
        for (frame, plan) in outputs
            .iter()
            .zip(pipeline.plans_with(&outputs, &kept))
        {
            let fault = match pipeline
                .kept()
                .contains(frame)
            {
                true => checked(pipeline, slice::from_ref(frame), &HashMap::new(), &kept)
                    .map(|(rows, _)| kept.extend(iter::zip([frame.clone()], rows)))
                    .err(),
                false => dropped(plan),
            };
            if let Some(fault) = fault {
                return Some(Fault {
                    node: Some(id.clone()),
                    ..fault
                });
            }
        }
    }
    None
}

/// Runs `plan` to its end, dropping every batch, and returns its fault if it fails.
fn dropped(plan: Result<LazyFrame, Fault>) -> Option<Fault> {
    let drop = PlanCallback::new(|_: DataFrame| Ok(false));
    let plan = plan.and_then(|plan| {
        plan.sink_batches(drop, false, None)
            .map_err(polars)
    });
    match plan {
        Ok(plan) => streamed(vec![plan]).err(),
        Err(fault) => Some(fault),
    }
}
