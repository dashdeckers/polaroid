//! Kept frames: collected level by level before the rest of a run, each level in one collect.

use std::collections::HashMap;
use std::time::{Duration, Instant};

use polaroid_core::{Fault, FrameId, Pipeline};
use polars::prelude::DataFrame;

use super::checked;

/// Returns `kept` and the rows of each level of `levels`, collected in order from those before.
#[expect(
    clippy::disallowed_methods,
    reason = "a run times each level for its log"
)]
pub(super) fn kept(
    pipeline: &Pipeline,
    levels: Vec<Vec<FrameId>>,
    kept: &HashMap<FrameId, DataFrame>,
    mut each: impl FnMut(&[FrameId], &[DataFrame], Duration, bool),
) -> Result<HashMap<FrameId, DataFrame>, Fault> {
    let mut kept = kept.clone();
    for level in levels {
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
