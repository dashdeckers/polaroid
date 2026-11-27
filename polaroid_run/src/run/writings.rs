//! The writers asked of a run: each a sound node asked once, its sink planned or its rows written.

use polaroid_core::registry::Writes;
use polaroid_core::{Checked, Fault, NodeId, Pipeline, Stage, State, Writing};
use polars::prelude::{DataFrame, LazyFrame};

use super::of;
use crate::door::Door;
use crate::stream::{polars, sunk};

/// Returns the writing of each of `writers`, refusing one asked twice or one that writes nothing.
pub(super) fn writings<'a>(
    pipeline: &'a Pipeline,
    writers: &[NodeId],
) -> Result<Vec<Writing<'a>>, Fault> {
    writers
        .iter()
        .enumerate()
        .map(|(at, id)| {
            let twice = writers
                .iter()
                .take(at)
                .any(|earlier| earlier == id);
            let writing = pipeline
                .writes()
                .find(|writing| &writing.frame.node == id);
            match (twice, writing) {
                (false, Some(writing)) => Ok(writing),
                (true, _) => Err(of(id, Fault::new(Stage::Run, "is asked to write twice"))),
                (false, None) => Err(of(id, Fault::new(Stage::Run, nothing(pipeline, id)))),
            }
        })
        .collect()
}

/// Returns why the node `id` writes nothing: missing, faulty, incomplete, not enabled or no writer.
fn nothing(
    pipeline: &Pipeline,
    id: &NodeId,
) -> String {
    let why = match pipeline.node(id) {
        None => "there is no such node",
        Some(Checked {
            state: State::Faulty(_),
            ..
        }) => "it is faulty",
        Some(Checked {
            state: State::Incomplete(_),
            ..
        }) => "it is incomplete",
        Some(Checked { enabled: false, .. }) => "it is not enabled",
        Some(_) => "its block does not write",
    };
    format!("writes nothing: {why}")
}

/// Returns the writers' plans, each sink's handed to Polars' `sink` with the file the door creates.
pub(super) fn sinks(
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

/// Calls the `write` of each writer that is no sink with its rows, in the order the writers came.
pub(super) fn write(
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
