//! Kept frames: collected level by level before the rest of a run, each level in one collect.

use std::collections::HashMap;
use std::time::{Duration, Instant};

use polaroid_core::{Fault, FrameId, Pipeline, Writing};
use polars::prelude::*;

use super::columns;
use crate::stream::streamed;

/// Collects the kept frames above `frames` and the writers' level by level, and returns their rows.
pub(super) fn held(
    pipeline: &Pipeline,
    frames: &[FrameId],
    writings: &[Writing],
    mut each: impl FnMut(&[FrameId], &[DataFrame], Duration),
) -> Result<HashMap<FrameId, DataFrame>, Fault> {
    let mut held = HashMap::new();
    for level in pipeline.levels(&asked(frames, writings)) {
        let started = Instant::now();
        let rows = pipeline
            .plans_with(&level, &held)
            .into_iter()
            .collect::<Result<Vec<LazyFrame>, Fault>>()
            .and_then(streamed)
            .and_then(|rows| columns(pipeline, &level, &rows, &[], &[]).map(|()| rows))
            .map_err(|fault| {
                let names: Vec<String> = level
                    .iter()
                    .map(|frame| format!("'{frame}'"))
                    .collect();
                let why = format!(
                    "collecting the kept frames {}: {}",
                    names.join(", "),
                    fault.why
                );
                Fault { why, ..fault }
            })?;
        each(&level, &rows, started.elapsed());
        held.extend(
            level
                .into_iter()
                .zip(rows),
        );
    }
    Ok(held)
}

/// Returns `frames` followed by the frame of each writer.
pub(super) fn asked(
    frames: &[FrameId],
    writings: &[Writing],
) -> Vec<FrameId> {
    frames
        .iter()
        .chain(
            writings
                .iter()
                .map(|writing| &writing.frame),
        )
        .cloned()
        .collect()
}
