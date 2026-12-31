//! What a runner answers of a collect: its frames, its writers, the node at fault.

use std::iter;

use polaroid_core::{Document, Fault, FrameId, NodeId, Pipeline, Stage};
use polaroid_run::{Output, locate, run_with};
use polars::prelude::DataFrame;

use crate::answer::{Answer, Head};
use crate::ask::Want;
use crate::worker::Worker;

/// The newest collect, for the pictures asked of it: its revision and its pipeline.
#[derive(Default)]
pub(crate) struct Collected {
    pub(crate) revision: u64,
    pub(crate) pipeline: Pipeline,
}

impl Worker {
    /// Collects the frames `wants` name of `document`, and runs `writers`.
    pub(crate) fn collect(
        &mut self,
        revision: u64,
        document: &Document,
        wants: &[Want],
        writers: Vec<NodeId>,
        is_handed_over: bool,
    ) -> Answer {
        let pipeline = self.pipeline(document);
        let without = wants
            .iter()
            .filter_map(|want| {
                Some((
                    pipeline
                        .led(&want.frame)
                        .ok()?,
                    left_out(want),
                ))
            })
            .collect();
        let frames: Vec<FrameId> = wants
            .iter()
            .map(|want| want.frame.clone())
            .collect();
        let mut collected = self
            .session
            .preview(&pipeline, &frames, &without);
        let mut written = match writers.is_empty() {
            true => Ok(()),
            false => self.written(&pipeline, &writers, is_handed_over),
        };
        let is_unnamed = |fault: &Fault| {
            fault.node.is_none() && matches!(fault.stage, Stage::Run | Stage::Panic)
        };
        // Polars names no node: each search names the one that failed for all that lie below it
        loop {
            let of: Vec<FrameId> = iter::zip(&frames, &collected)
                .filter(|(_, gave)| matches!(gave, Err(fault) if is_unnamed(fault)))
                .map(|(frame, _)| frame.clone())
                .collect();
            let by = match &written {
                Err(fault) if is_unnamed(fault) => &writers[..],
                _ => &[],
            };
            let Some(failed) = locate(&pipeline, &of, by) else {
                break;
            };
            let is_below = |ids: &[NodeId]| {
                pipeline
                    .upstream(ids)
                    .iter()
                    .any(|id| failed.node.as_ref() == Some(id))
            };
            for (frame, gave) in iter::zip(&frames, &mut collected) {
                if let Err(fault) = gave
                    && is_unnamed(fault)
                    && let Ok(led) = pipeline.led(frame)
                    && is_below(&[led.node])
                {
                    *fault = failed.clone();
                }
            }
            if let Err(fault) = &mut written
                && is_unnamed(fault)
                && is_below(&writers)
            {
                *fault = failed.clone();
            }
        }
        let answer = Answer::Collected {
            revision,
            frames: frames
                .iter()
                .cloned()
                .zip(
                    collected
                        .iter()
                        .map(head),
                )
                .collect(),
            writers,
            written,
            size: self.session.size() as u64,
        };
        let rows = frames
            .iter()
            .cloned()
            .zip(collected)
            .collect();
        self.reader
            .hold(revision, rows);
        self.collected = Collected { revision, pipeline };
        answer
    }

    /// Writes the targets of `writers` into the output directory of the file opened, as a Run.
    fn written(
        &self,
        pipeline: &Pipeline,
        writers: &[NodeId],
        is_handed_over: bool,
    ) -> Result<(), Fault> {
        let unsaved = "the file is not saved yet, so there is no directory to write into";
        let file = self
            .file
            .as_deref()
            .ok_or_else(|| Fault::new(Stage::Output, unsaved))?;
        let directory = Output::named(pipeline)?;
        let output = match is_handed_over {
            true => Output::hand_over(&directory, file),
            false => Output::open(&directory, file),
        }?;
        // the log is the lock that keeps another run out of the directory
        let _lock = output.log()?;
        let kept = self.session.kept();
        run_with(pipeline, writers, &output, &kept, |_, _, _, _| ()).map(|_| ())
    }
}

/// Returns the columns `want` leaves out of its frame, as the session takes them.
fn left_out(want: &Want) -> Vec<polars::prelude::PlSmallStr> {
    want.without
        .iter()
        .map(|column| {
            column
                .as_str()
                .into()
        })
        .collect()
}

/// Returns the head of the rows that came, or the fault that came in their place.
fn head(rows: &Result<DataFrame, Fault>) -> Result<Head, Fault> {
    rows.as_ref()
        .map(Head::of)
        .map_err(Fault::clone)
}
