//! The columns a run gave, compared with the columns the check found.

use polaroid_core::registry::Writes;
use polaroid_core::{Fault, FrameId, Pipeline, Stage, Writing};
use polars::prelude::*;

use super::of;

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
        let found = pipeline.columns(frame)?;
        if rows.schema() != &found {
            let listed = |schema: &Schema| {
                schema
                    .iter()
                    .map(|(name, kind)| format!("{name}: {kind}"))
                    .collect::<Vec<String>>()
                    .join(", ")
            };
            let why = format!(
                "the run gave the columns {}, and the check found {}",
                listed(rows.schema()),
                listed(&found)
            );
            return Err(of(&frame.node, Fault::new(Stage::Columns, why)));
        }
    }
    Ok(())
}
