//! `run` and `collect`: every check first, the kept frames level by level, the rest, the writes.

mod held;
mod writings;

use std::collections::HashMap;
use std::time::Duration;

use polaroid_core::registry::Writes;
use polaroid_core::{Fault, FrameId, NodeId, Pipeline, Stage, Writing};
use polars::prelude::*;

use self::held::held;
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
    run_with(pipeline, frames, writers, output, mode, |_, _, _| ())
}

/// Runs as `run` does, and calls `each` with every level of kept frames, its rows and its time.
pub fn run_with(
    pipeline: &Pipeline,
    frames: &[FrameId],
    writers: &[NodeId],
    output: &Output,
    mode: Mode,
    each: impl FnMut(&[FrameId], &[DataFrame], Duration),
) -> Result<Vec<DataFrame>, Fault> {
    let writings = writings(pipeline, writers)?;
    let frames = led(pipeline, frames)?;
    clashes(pipeline, &frames, &writings, output)?;
    let (plans, written) = plans(pipeline, &frames, &writings, &HashMap::new())?;
    let door = Door::open(output, mode, &writings)?;
    let held = held(pipeline, &frames, &writings, each)?;
    let (plans, written) = match held.is_empty() {
        true => (plans, written),
        false => self::plans(pipeline, &frames, &writings, &held)?,
    };
    let written = sinks(written, &writings, &door)?;
    let (rows, written) = collected(plans, written)?;
    columns(pipeline, &frames, &rows, &writings, &written)?;
    write(&writings, written, &door)?;
    door.finish()?;
    Ok(rows)
}

/// Collects `frames` of `pipeline` in the order asked, and touches no file, directory or lock.
pub fn collect(
    pipeline: &Pipeline,
    frames: &[FrameId],
) -> Result<Vec<DataFrame>, Fault> {
    let frames = led(pipeline, frames)?;
    let held = held(pipeline, &frames, &[], |_, _, _| ())?;
    checked(pipeline, &frames, &held)
}

/// Collects `frames` in one call with `held` read, and returns their rows once their columns pass.
fn checked(
    pipeline: &Pipeline,
    frames: &[FrameId],
    held: &HashMap<FrameId, DataFrame>,
) -> Result<Vec<DataFrame>, Fault> {
    let (plans, _) = plans(pipeline, frames, &[], held)?;
    let (rows, _) = collected(plans, Vec::new())?;
    columns(pipeline, frames, &rows, &[], &[])?;
    Ok(rows)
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

/// Asks the pipeline once for the plans of `frames` and of each writer's frame, with `held` read.
fn plans(
    pipeline: &Pipeline,
    frames: &[FrameId],
    writings: &[Writing],
    held: &HashMap<FrameId, DataFrame>,
) -> Result<(Vec<LazyFrame>, Vec<LazyFrame>), Fault> {
    let mut plans = pipeline
        .plans_with(&asked(frames, writings), held)
        .into_iter()
        .collect::<Result<Vec<LazyFrame>, Fault>>()?
        .into_iter();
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

/// Collects the plans of the frames and of the writers in one call, and returns their rows apart.
fn collected(
    plans: Vec<LazyFrame>,
    written: Vec<LazyFrame>,
) -> Result<(Vec<DataFrame>, Vec<DataFrame>), Fault> {
    let wanted = plans.len();
    let mut rows = streamed(
        plans
            .into_iter()
            .chain(written)
            .collect(),
    )?
    .into_iter();
    let frames = rows
        .by_ref()
        .take(wanted)
        .collect();
    Ok((frames, rows.collect()))
}

/// Refuses the first frame collected, wanted or for a `write`, whose columns are not as checked.
fn columns(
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
