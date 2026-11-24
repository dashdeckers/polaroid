//! Kept frames: collected level by level before the rest of a run, each level in one collect.

use std::collections::HashMap;
use std::time::{Duration, Instant};

use polaroid_core::{Fault, FrameId, Pipeline, Writing};
use polars::prelude::DataFrame;

use super::{asked, checked};

/// Collects the kept frames above `frames` and the writers' level by level, and returns their rows.
pub(super) fn held(
    pipeline: &Pipeline,
    frames: &[FrameId],
    writings: &[Writing],
    mut each: impl FnMut(&[FrameId], &[DataFrame], Duration, bool),
) -> Result<HashMap<FrameId, DataFrame>, Fault> {
    let mut held = HashMap::new();
    for level in pipeline.levels(&asked(frames, writings)) {
        let started = Instant::now();
        let (rows, unshared) = checked(pipeline, &level, &held).map_err(|fault| Fault {
            why: format!(
                "collecting the kept frames {}: {}",
                level
                    .iter()
                    .map(|frame| format!("'{frame}'"))
                    .collect::<Vec<String>>()
                    .join(", "),
                fault.why
            ),
            ..fault
        })?;
        each(&level, &rows, started.elapsed(), unshared);
        held.extend(
            level
                .into_iter()
                .zip(rows),
        );
    }
    Ok(held)
}
