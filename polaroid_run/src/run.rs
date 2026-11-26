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
use self::writings::writings;
use crate::door::{Door, Mode};
use crate::output::Output;
use crate::sources::clashes;
use crate::stream::{polars, streamed, sunk};

/// Runs `pipeline` into `output`: writes the targets of `writers`, and returns `frames` in order.
pub fn run(
    pipeline: &Pipeline,
    frames: &[FrameId],
    writers: &[NodeId],
    output: &Output,
    mode: Mode,
) -> Result<Vec<DataFrame>, Fault> {
    run_with(
        pipeline,
        frames,
        writers,
        output,
        mode,
        &HashMap::new(),
        |_, _, _, _| (),
    )
    .map(|(rows, _)| rows)
}

/// Runs as `run` does from `kept`, calls `each` per level, says if the last is unshared.
pub fn run_with(
    pipeline: &Pipeline,
    frames: &[FrameId],
    writers: &[NodeId],
    output: &Output,
    mode: Mode,
    kept: &HashMap<FrameId, DataFrame>,
    each: impl FnMut(&[FrameId], &[DataFrame], Duration, bool),
) -> Result<(Vec<DataFrame>, bool), Fault> {
    let writings = writings(pipeline, writers)?;
    let frames = led(pipeline, frames)?;
    clashes(pipeline, &frames, &writings, output)?;
    let (plans, written) = plans(pipeline, &frames, &writings, kept)?;
    let door = Door::open(output, mode, &writings)?;
    let all = self::kept::kept(pipeline, &frames, &writings, kept, each)?;
    let (plans, written) = match all.len() == kept.len() {
        true => (plans, written),
        false => self::plans(pipeline, &frames, &writings, &all)?,
    };
    let written = sinks(written, &writings, &door)?;
    let (rows, written, unshared) = collected(plans, written)?;
    let whole = HashMap::new();
    columns(pipeline, &frames, &rows, &writings, &written, &whole)?;
    write(&writings, written, &door)?;
    door.finish()?;
    Ok((rows, unshared))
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
    let frames = led(pipeline, frames)?;
    let all = self::kept::kept(pipeline, &frames, &[], kept, each)?;
    checked(pipeline, &frames, without, &all)
}

/// Collects `frames` less the columns of `without` in one call from `kept`: rows, and if unshared.
pub(crate) fn checked(
    pipeline: &Pipeline,
    frames: &[FrameId],
    without: &HashMap<FrameId, Vec<PlSmallStr>>,
    kept: &HashMap<FrameId, DataFrame>,
) -> Result<(Vec<DataFrame>, bool), Fault> {
    let (plans, _) = plans(pipeline, frames, &[], kept)?;
    let plans = std::iter::zip(frames, plans)
        .map(|(frame, plan)| match without.get(frame) {
            Some(names) => plan.drop(by_name(names.clone(), false, false)),
            None => plan,
        })
        .collect();
    let (rows, _, unshared) = collected(plans, Vec::new())?;
    columns(pipeline, frames, &rows, &[], &[], without)?;
    Ok((rows, unshared))
}

/// Returns each frame of `frames` as the pipeline names it.
fn led(
    pipeline: &Pipeline,
    frames: &[FrameId],
) -> Result<Vec<FrameId>, Fault> {
    frames
        .iter()
        .map(|frame| pipeline.led(frame))
        .collect()
}

/// Returns `frames` followed by the frame of each writer.
fn asked(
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

/// Asks the pipeline once for the plans of `frames` and of each writer's frame, with `kept` read.
fn plans(
    pipeline: &Pipeline,
    frames: &[FrameId],
    writings: &[Writing],
    kept: &HashMap<FrameId, DataFrame>,
) -> Result<(Vec<LazyFrame>, Vec<LazyFrame>), Fault> {
    let asked = asked(frames, writings);
    let mut plans = planned(pipeline, &asked, pipeline.plans_with(&asked, kept))?.into_iter();
    let wanted = plans
        .by_ref()
        .take(frames.len())
        .collect();
    Ok((wanted, plans.collect()))
}

/// Returns the writers' plans, each sink's handed to Polars' `sink` with the file the door creates.
fn sinks(
    plans: Vec<LazyFrame>,
    writings: &[Writing],
    door: &Door,
) -> Result<Vec<LazyFrame>, Fault> {
    writings
        .iter()
        .zip(plans)
        .map(|(writing, plan)| {
            let node = &writing.frame.node;
            match writing.writes {
                Writes::Sink(format) => {
                    sunk(plan, format, door.create_file(node)?).map_err(|e| of(node, polars(e)))
                }
                _ => Ok(plan),
            }
        })
        .collect()
}

/// Collects the frames' and writers' plans in one call: rows apart, and whether it shared nothing.
fn collected(
    plans: Vec<LazyFrame>,
    written: Vec<LazyFrame>,
) -> Result<(Vec<DataFrame>, Vec<DataFrame>, bool), Fault> {
    let wanted = plans.len();
    let (rows, unshared) = streamed(
        plans
            .into_iter()
            .chain(written)
            .collect(),
    )?;
    let mut rows = rows.into_iter();
    let frames = rows
        .by_ref()
        .take(wanted)
        .collect();
    Ok((frames, rows.collect(), unshared))
}

/// Calls the `write` of each writer that is no sink with its rows, in the order the writers came.
fn write(
    writings: &[Writing],
    written: Vec<DataFrame>,
    door: &Door,
) -> Result<(), Fault> {
    for (writing, rows) in writings
        .iter()
        .zip(written)
    {
        let node = &writing.frame.node;
        match writing.writes {
            Writes::Sink(_) => Ok(()),
            Writes::Write(write) => write(rows, door.create_file(node)?),
            Writes::WriteFiles(write) => write(
                rows,
                door.create_directory(node)?
                    .as_ref(),
            ),
        }
        .map_err(|fault| of(node, fault))?;
    }
    Ok(())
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
