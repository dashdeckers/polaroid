//! The columns a run gave, compared with the columns the check found.

use polaroid_core::registry::Writes;
use polaroid_core::{Fault, FrameId, NodeId, Pipeline, Stage, Writing, caught};
use polars::prelude::*;

use super::of;
use crate::stream::polars;

/// Refuses the first frame collected, wanted or for a `write`, whose columns are not as checked.
pub(super) fn columns(
    pipeline: &Pipeline,
    frames: &[FrameId],
    rows: &[DataFrame],
    writings: &[Writing],
    written: &[DataFrame],
) -> Result<(), Fault> {
    let writes = writings
        .iter()
        .zip(written)
        .filter(|(writing, _)| !matches!(writing.writes, Writes::Sink(_)))
        .map(|(writing, rows)| (&writing.frame, rows));
    for (frame, rows) in frames
        .iter()
        .zip(rows)
        .chain(writes)
    {
        compared(&frame.node, rows.schema(), &*pipeline.columns(frame)?)?;
    }
    Ok(())
}

/// Returns the plans of `frames` once the columns Polars plans for each are those the check found.
pub(super) fn planned(
    pipeline: &Pipeline,
    frames: &[FrameId],
    plans: Vec<Result<LazyFrame, Fault>>,
) -> Result<Vec<LazyFrame>, Fault> {
    frames
        .iter()
        .zip(plans)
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
