//! Kept frames: collected level by level before the rest of a run, each level in one collect.

use std::collections::HashMap;
use std::time::{Duration, Instant};

use polaroid_core::{Fault, FrameId, Pipeline, Writing};
use polars::prelude::DataFrame;

use super::{asked, checked};

/// Returns `given` and the kept frames above `frames` and the writers', collected level by level.
pub(super) fn kept(
    pipeline: &Pipeline,
    frames: &[FrameId],
    writings: &[Writing],
    given: &HashMap<FrameId, DataFrame>,
    mut each: impl FnMut(&[FrameId], &[DataFrame], Duration, bool),
) -> Result<HashMap<FrameId, DataFrame>, Fault> {
    let mut kept = given.clone();
    for level in pipeline.levels(&asked(frames, writings), given) {
        let started = Instant::now();
        let (rows, unshared) =
            checked(pipeline, &level, &HashMap::new(), &kept).map_err(|fault| Fault {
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
        kept.extend(
            level
                .into_iter()
                .zip(rows),
        );
    }
    Ok(kept)
}
