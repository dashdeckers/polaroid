//! `run`: every writer of a sound file run into its output directory, and what it did logged.

use std::collections::HashMap;
use std::ffi::OsString;
use std::fmt::Display;
use std::path::Path;
use std::time::Duration;

use polaroid_core::{Fault, FrameId, NodeId, Pipeline, Registry, Stage, State, Writing, caught};
use polaroid_run::{Mode, Output};
use polaroid_trust::User;
use polars::prelude::DataFrame;

use crate::log::Log;
use crate::opened::{incomplete, loaded, opened};
use crate::plugins::said;
use crate::print::{self, Status};

/// The end of the line about a collect that Polars ran again without common-subplan elimination.
const UNSHARED: &str = "and ran it without sharing them: steps read more than once were computed \
                        once for each plan that reads them";

/// Checks `file`, runs every node that writes into its output directory, and logs what it did.
pub fn run(
    file: &Path,
    locate: bool,
    verbose: bool,
    allow: &[String],
    registry: &mut Registry,
    user: &User,
    arguments: &[OsString],
) -> Status {
    let mut log = Log::new();
    let given: Vec<String> = arguments
        .iter()
        .map(|argument| format!("{argument:?}"))
        .collect();
    log.line(&given.join(" "));
    log.line(&print::version());
    let ran = loaded(file).and_then(|document| {
        let plugins = polaroid_library::plugins(user, Some(file), allow, registry).map_err(said)?;
        for line in plugins.lines() {
            log.tell(&line);
        }
        let pipeline = opened(&document, file, registry, &plugins.kernels);
        let writers = pipeline
            .writers()
            .map_err(|_| {
                for fault in pipeline.faults() {
                    print::err(&fault.to_string());
                }
                Status::Faults
            })?;
        ran(file, &pipeline, &writers, locate, verbose, &mut log)
    });
    match ran {
        Ok(()) => Status::Done,
        Err(status) => status,
    }
}

/// Runs `writers` of `pipeline` as `run` says; the status is that of the first step that fails.
fn ran(
    file: &Path,
    pipeline: &Pipeline,
    writers: &[NodeId],
    locate: bool,
    verbose: bool,
    log: &mut Log,
) -> Result<(), Status> {
    log.line(&format!(
        "checked {} nodes, {} of them incomplete, in {:.3} s",
        pipeline
            .order()
            .len(),
        incomplete(pipeline).len(),
        log.seconds()
    ));
    for line in unwritten(pipeline) {
        log.tell(&line);
    }
    if writers.is_empty() {
        print::err("the file has no enabled node that writes: there is nothing to run");
        return Err(Status::Failed);
    }
    let writes: Vec<Writing> = pipeline
        .writes()
        .collect();
    let output = Output::named(pipeline)
        .and_then(|directory| Output::open(&directory, file))
        .and_then(|output| {
            log.open(&output)
                .map(|()| output)
        })
        .map_err(|fault| {
            print::err(&fault.to_string());
            Status::Failed
        })?;
    let (real, directory) = (output.pipeline(), output.directory());
    log.line(&format!("pipeline file `{}`", real.display()));
    log.line(&format!("output directory `{}`", directory.display()));
    log.line(&format!("writers {}", quoted(writers)));
    if verbose {
        plans(log, pipeline, &writes);
    }
    let started = log.seconds();
    let level = |frames: &[FrameId], rows: &[DataFrame], took: Duration, unshared: bool| {
        let bytes: usize = rows
            .iter()
            .map(DataFrame::estimated_size)
            .sum();
        log.line(&format!(
            "collected the kept frames {}: {:.1} MB kept, in {:.3} s",
            quoted(frames),
            bytes as f64 / 1e6,
            took.as_secs_f64()
        ));
        if unshared {
            log.line(&format!(
                "Polars could not plan the shared parts of the collect of the kept frames {}, \
                 {UNSHARED}",
                quoted(frames)
            ));
        }
    };
    let ran = polaroid_run::run_with(
        pipeline,
        &[],
        writers,
        &output,
        Mode::Swap,
        &HashMap::new(),
        level,
    );
    if let Ok((_, true)) = ran {
        log.line(&format!(
            "Polars could not plan the shared parts of the last collect {UNSHARED}"
        ));
    }
    log.line(&format!("ran in {:.3} s", log.seconds() - started));
    let Err(fault) = ran else {
        let targets: Vec<_> = writes
            .iter()
            .map(|writing| {
                writing
                    .target
                    .display()
            })
            .collect();
        log.tell(&format!(
            "wrote {} into `{}` in {:.2} s",
            quoted(&targets),
            output
                .directory()
                .display(),
            log.seconds()
        ));
        return Ok(());
    };
    failed(&fault, pipeline, writers, locate, log);
    Err(Status::Failed)
}

/// Writes into the log the plan of each of `writes` as Polars optimizes it, or why it has none.
fn plans(
    log: &mut Log,
    pipeline: &Pipeline,
    writes: &[Writing],
) {
    let frames: Vec<_> = writes
        .iter()
        .map(|writing| {
            writing
                .frame
                .clone()
        })
        .collect();
    for (frame, plan) in frames
        .iter()
        .zip(pipeline.plans(&frames))
    {
        let text = match plan.and_then(|plan| caught(|| plan.explain(true))) {
            Ok(Ok(text)) => text,
            Ok(Err(error)) => error.to_string(),
            Err(fault) => fault.to_string(),
        };
        log.line(&format!("the plan of `{}`:\n{text}", frame.node));
    }
}

/// Says `fault`; for one of Polars that names no node, how to find it, or with `locate` finds it.
fn failed(
    fault: &Fault,
    pipeline: &Pipeline,
    writers: &[NodeId],
    locate: bool,
    log: &mut Log,
) {
    log.tell(&fault.to_string());
    if fault.node.is_some() || !matches!(fault.stage, Stage::Run | Stage::Panic) {
        return;
    }
    if !locate {
        log.tell(
            "Polars does not say which node failed: run again with `--locate` to find it, which \
             runs each node above the targets alone",
        );
        return;
    }
    log.line("looking for the first node that fails alone");
    let started = log.seconds();
    let found = polaroid_run::locate(pipeline, &[], writers);
    log.line(&format!("looked in {:.3} s", log.seconds() - started));
    match found {
        Some(found) => log.tell(&format!("the first node that fails alone: {found}")),
        None => log.tell("no node fails alone"),
    }
}

/// Returns a line for each incomplete node that would write, with why it is incomplete.
fn unwritten(pipeline: &Pipeline) -> Vec<String> {
    pipeline
        .order()
        .iter()
        .filter_map(|id| {
            let State::Incomplete(fault) = &pipeline
                .node(id)?
                .state
            else {
                return None;
            };
            pipeline
                .block(id)?
                .target()?;
            Some(format!(
                "`{id}` is incomplete and writes nothing: {}",
                fault.why
            ))
        })
        .collect()
}

/// Returns `items` each in backticks, joined by commas.
fn quoted(items: &[impl Display]) -> String {
    items
        .iter()
        .map(|item| format!("`{item}`"))
        .collect::<Vec<String>>()
        .join(", ")
}
