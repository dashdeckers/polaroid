//! `run`: every writer of a sound file run into its output directory, and what it did logged.

use std::ffi::OsString;
use std::fmt::Display;
use std::path::Path;

use polaroid_core::{FrameId, NodeId, Pipeline, Registry, Stage, State, caught};
use polaroid_run::{Mode, Output};
use polaroid_trust::User;

use crate::log::Log;
use crate::opened::{plugins, sound};
use crate::print::{self, Status};

/// Checks `file`, runs every node that writes into its output directory, and logs what it did.
pub fn run(
    file: &Path,
    (locate, verbose): (bool, bool),
    allow: &[String],
    registry: &Registry,
    user: &Result<User, String>,
    arguments: &[OsString],
) -> Status {
    let mut log = Log::new();
    let given: Vec<_> = arguments
        .iter()
        .map(|argument| argument.to_string_lossy())
        .collect();
    log.line(&given.join(" "));
    log.line(&format!("polaroid for Polars {}", polars::VERSION));
    let ran = plugins(Some(file), allow, user).and_then(|plugins| {
        for line in plugins.lines() {
            log.said(&line);
        }
        let pipeline = sound(file, registry, &plugins.kernels())?;
        ran(file, pipeline, locate, verbose, &mut log)
    });
    match ran {
        Ok(()) => Status::Done,
        Err(status) => status,
    }
}

/// Runs the writers of `pipeline` as `run` says; the status is that of the first step that fails.
fn ran(
    file: &Path,
    pipeline: Pipeline,
    locate: bool,
    verbose: bool,
    log: &mut Log,
) -> Result<(), Status> {
    let waiting = pipeline
        .order()
        .iter()
        .filter_map(|id| pipeline.node(id))
        .filter(|node| matches!(node.state, State::Incomplete(_)))
        .count();
    log.line(&format!(
        "checked {} nodes, {waiting} of them incomplete, in {:.3} s",
        pipeline
            .order()
            .len(),
        log.seconds()
    ));
    for line in &incomplete(&pipeline) {
        log.said(line);
    }
    let frames: Vec<FrameId> = pipeline
        .writes()
        .map(|writing| writing.frame)
        .collect();
    let writers: Vec<NodeId> = frames
        .iter()
        .map(|frame| frame.node.clone())
        .collect();
    if writers.is_empty() {
        print::err("the file has no node that writes: there is nothing to run");
        return Err(Status::Failed);
    }
    let output = Output::named(&pipeline)
        .and_then(|directory| Output::open(&directory, file))
        .and_then(|output| {
            log.open(&output)
                .map(|()| output)
        })
        .map_err(|fault| {
            print::err(&fault.to_string());
            Status::Failed
        })?;
    let real = file
        .canonicalize()
        .unwrap_or_else(|_| file.to_path_buf());
    log.line(&format!("pipeline file `{}`", real.display()));
    log.line(&format!(
        "output directory `{}`",
        output
            .directory()
            .display()
    ));
    log.line(&format!("writers {}", quoted(&writers)));
    if verbose {
        plans(log, &pipeline, &frames);
    }
    let started = log.seconds();
    let ran = polaroid_run::run(&pipeline, &[], &writers, &output, Mode::Swap);
    log.line(&format!("ran in {:.3} s", log.seconds() - started));
    let Err(fault) = ran else {
        let targets: Vec<_> = pipeline
            .writes()
            .map(|writing| {
                writing
                    .target
                    .display()
            })
            .collect();
        log.said(&format!(
            "wrote {} into `{}` in {:.2} s",
            quoted(&targets),
            output
                .directory()
                .display(),
            log.seconds()
        ));
        return Ok(());
    };
    log.said(&fault.to_string());
    if fault.node.is_none() && matches!(fault.stage, Stage::Run | Stage::Panic) {
        located(log, &pipeline, &writers, locate);
    }
    Err(Status::Failed)
}

/// Writes into the log the plan of each of `frames` as Polars optimizes it, or why it has none.
fn plans(
    log: &mut Log,
    pipeline: &Pipeline,
    frames: &[FrameId],
) {
    for (frame, plan) in frames
        .iter()
        .zip(pipeline.plans(frames))
    {
        let text = match plan.and_then(|plan| caught(|| plan.explain(true))) {
            Ok(Ok(text)) => text,
            Ok(Err(error)) => error.to_string(),
            Err(fault) => fault.to_string(),
        };
        log.line(&format!("the plan of `{}`:\n{text}", frame.node));
    }
}

/// Says how to find the node that Polars does not name, or with `locate` finds it alone.
fn located(
    log: &mut Log,
    pipeline: &Pipeline,
    writers: &[NodeId],
    locate: bool,
) {
    if !locate {
        log.said(
            "Polars does not say which node failed: run again with `--locate` to find it, which \
             runs each node above the targets alone",
        );
        return;
    }
    log.line("looking for the first node that fails alone");
    match polaroid_run::locate(pipeline, &[], writers) {
        Some(found) => log.said(&format!("the first node that fails alone: {found}")),
        None => log.said("no node fails alone"),
    }
}

/// Returns a line for each incomplete node that would write, with why it is incomplete.
fn incomplete(pipeline: &Pipeline) -> Vec<String> {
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
