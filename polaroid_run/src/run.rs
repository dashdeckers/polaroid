//! `run` and `collect`: every check first, the kept frames level by level, the rest, the writes.

mod columns;
mod kept;
mod writings;

use std::collections::HashMap;
use std::time::Duration;

use polaroid_core::registry::Writes;
use polaroid_core::{Fault, FrameId, NodeId, Pipeline, Writing};
use polars::prelude::*;

use self::columns::{columns, planned};
use self::writings::{sinks, write, writings};
use crate::door::Door;
use crate::output::Output;
use crate::sources::clashes;
use crate::stream::streamed;

/// Runs `pipeline` into `output`: writes the targets of `writers`, all of them or none.
pub fn run(
    pipeline: &Pipeline,
    writers: &[NodeId],
    output: &Output,
) -> Result<(), Fault> {
    run_with(pipeline, writers, output, &HashMap::new(), |_, _, _, _| ()).map(|_| ())
}

/// Runs as `run` does from `kept`, calls `each` per level, says if the last collect is unshared.
pub fn run_with(
    pipeline: &Pipeline,
    writers: &[NodeId],
    output: &Output,
    kept: &HashMap<FrameId, DataFrame>,
    each: impl FnMut(&[FrameId], &[DataFrame], Duration, bool),
) -> Result<bool, Fault> {
    let writings = writings(pipeline, writers)?;
    let frames: Vec<FrameId> = writings
        .iter()
        .map(|Writing { frame, .. }| frame.clone())
        .collect();
    clashes(pipeline, &writings, output)?;
    let first = planned(pipeline, &frames, kept)?;
    let door = Door::open(output, &writings)?;
    let levels = pipeline.levels(&frames, kept);
    let plans = match levels.is_empty() {
        true => first,
        false => {
            let kept = self::kept::kept(pipeline, levels, kept, each)?;
            planned(pipeline, &frames, &kept)?
        }
    };
    let (rows, unshared) = streamed(sinks(plans, &writings, &door)?)?;
    // the rows of a sink are in its file, so there are none to compare
    let written = writings
        .iter()
        .zip(&rows)
        .filter(|(writing, _)| !matches!(writing.writes, Writes::Sink(_)))
        .map(|(writing, rows)| (&writing.frame, rows));
    columns(pipeline, written, &HashMap::new())?;
    write(&writings, rows, &door)?;
    door.finish()?;
    Ok(unshared)
}

/// Collects `frames` of `pipeline` in the order asked, and touches no file, directory or lock.
pub fn collect(
    pipeline: &Pipeline,
    frames: &[FrameId],
) -> Result<Vec<DataFrame>, Fault> {
    collect_with(
        pipeline,
        frames,
        &HashMap::new(),
        &HashMap::new(),
        |_, _, _, _| (),
    )
    .map(|(rows, _)| rows)
}

/// Collects as `collect` does from `kept`, less the columns of `without`, answering as `run_with`.
pub fn collect_with(
    pipeline: &Pipeline,
    frames: &[FrameId],
    without: &HashMap<FrameId, Vec<PlSmallStr>>,
    kept: &HashMap<FrameId, DataFrame>,
    each: impl FnMut(&[FrameId], &[DataFrame], Duration, bool),
) -> Result<(Vec<DataFrame>, bool), Fault> {
    let frames = frames
        .iter()
        .map(|frame| pipeline.led(frame))
        .collect::<Result<Vec<FrameId>, Fault>>()?;
    // a kept frame asked less a column is collected with the rest, so nothing computes the column
    let is_whole = |frame: &FrameId| {
        without
            .get(frame)
            .is_none_or(Vec::is_empty)
    };
    let mut levels = pipeline.levels(&frames, kept);
    levels
        .iter_mut()
        .for_each(|level| level.retain(is_whole));
    levels.retain(|level| !level.is_empty());
    let kept = self::kept::kept(pipeline, levels, kept, each)?;
    checked(pipeline, &frames, without, &kept)
}

/// Collects `frames` less the columns of `without` in one call from `kept`: rows, and if unshared.
pub(crate) fn checked(
    pipeline: &Pipeline,
    frames: &[FrameId],
    without: &HashMap<FrameId, Vec<PlSmallStr>>,
    kept: &HashMap<FrameId, DataFrame>,
) -> Result<(Vec<DataFrame>, bool), Fault> {
    let plans = std::iter::zip(frames, planned(pipeline, frames, kept)?)
        .map(|(frame, plan)| match without.get(frame) {
            Some(names) => plan.drop(by_name(names.clone(), false, false)),
            None => plan,
        })
        .collect();
    let (rows, unshared) = streamed(plans)?;
    columns(
        pipeline,
        frames
            .iter()
            .zip(&rows),
        without,
    )?;
    Ok((rows, unshared))
}

/// Returns `fault` as a fault of the node `id`.
fn of(
    id: &NodeId,
    fault: Fault,
) -> Fault {
    Fault {
        node: Some(id.clone()),
        ..fault
    }
}
