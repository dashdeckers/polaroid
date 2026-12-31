//! The columns a run gave, compared with the columns the check found.

use std::collections::HashMap;
use std::sync::Arc;

use polaroid_core::{Fault, FrameId, NodeId, Pipeline, Stage, caught};
use polars::prelude::*;

use super::of;
use crate::stream::polars;

/// Refuses the first frame of `given` whose rows have not the check's columns less `without`.
pub(super) fn columns<'a>(
    pipeline: &Pipeline,
    given: impl Iterator<Item = (&'a FrameId, &'a DataFrame)>,
    without: &HashMap<FrameId, Vec<PlSmallStr>>,
) -> Result<(), Fault> {
    for (frame, rows) in given {
        let mut found = pipeline.columns(frame)?;
        for name in without
            .get(frame)
            .into_iter()
            .flatten()
        {
            Arc::make_mut(&mut found).shift_remove(name);
        }
        compared(&frame.node, rows.schema(), &found)?;
    }
    Ok(())
}

/// Returns the plans of `frames` read from `kept`, once Polars plans the check's columns for each.
pub(super) fn planned(
    pipeline: &Pipeline,
    frames: &[FrameId],
    kept: &HashMap<FrameId, DataFrame>,
) -> Result<Vec<LazyFrame>, Fault> {
    frames
        .iter()
        .zip(pipeline.plans_with(frames, kept))
        .map(|(frame, plan)| {
            let mut plan = plan?;
            let schema = caught(|| plan.collect_schema())?.map_err(polars)?;
            compared(&frame.node, &schema, &*pipeline.columns(frame)?).map(|()| plan)
        })
        .collect()
}

/// Refuses the node `id` when `schema` is not `found`, the check's columns.
fn compared(
    id: &NodeId,
    schema: &Schema,
    found: &Schema,
) -> Result<(), Fault> {
    if schema == found {
        return Ok(());
    }
    let listed = |schema: &Schema| {
        schema
            .iter()
            .map(|(name, kind)| format!("{name}: {kind}"))
            .collect::<Vec<String>>()
            .join(", ")
    };
    let why = format!(
        "the run gave the columns {}, and the check found {}",
        listed(schema),
        listed(found)
    );
    Err(of(id, Fault::new(Stage::Columns, why)))
}
