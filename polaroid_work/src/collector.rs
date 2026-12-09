//! What a runner answers of a collect: its frames, the facts asked, its writers, the node at fault.

use std::collections::HashMap;

use polaroid_core::{Document, Fault, FrameId, NodeId, Pipeline, Stage};
use polaroid_run::{Mode, Output, locate, run_with};
use polars::prelude::DataFrame;

use crate::answer::{Answer, Column, Head};
use crate::ask::{Fact, Want};
use crate::facts::holds;
use crate::worker::Worker;

/// The newest collect, for `Locate`: what was asked of which pipeline.
#[derive(Default)]
pub(crate) struct Collected {
    pub(crate) revision: u64,
    pub(crate) pipeline: Pipeline,
    /// The file as it was collected, which a picture is asked of in another view.
    pub(crate) document: Option<Document>,
    frames: Vec<FrameId>,
    writers: Vec<NodeId>,
}

impl Worker {
    /// Collects the frames `wants` name of `document`, tells `facts`, and runs `writers`.
    pub(crate) fn collect(
        &mut self,
        revision: u64,
        document: &Document,
        wants: &[Want],
        facts: Vec<Fact>,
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
        let (collected, _) = self
            .session
            .preview(&pipeline, &frames, &without);
        let kept = self.session.kept();
        let written = match writers.is_empty() {
            true => Ok(()),
            false => self.written(&pipeline, &writers, &kept, is_handed_over),
        };
        let told = |fact: Fact| {
            let holds = holds(&pipeline, &kept, &fact)?;
            Some(Column { fact, holds })
        };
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
            facts: facts
                .into_iter()
                .filter_map(told)
                .collect(),
            written,
            size: self.session.size() as u64,
        };
        let rows = frames
            .iter()
            .cloned()
            .zip(collected)
            .filter_map(|(frame, rows)| Some((frame, rows.ok()?)))
            .collect();
        self.reader
            .hold(revision, rows);
        self.collected = Collected {
            revision,
            pipeline,
            document: Some(document.clone()),
            frames,
            writers,
        };
        answer
    }

    /// Writes the targets of `writers` into the output directory of the file opened, as a Run.
    fn written(
        &self,
        pipeline: &Pipeline,
        writers: &[NodeId],
        kept: &HashMap<FrameId, DataFrame>,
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
        run_with(
            pipeline,
            &[],
            writers,
            &output,
            Mode::Swap,
            kept,
            |_, _, _, _| (),
        )
        .map(|_| ())
    }

    /// Looks for the node that made the newest collect fail, each node run alone.
    pub(crate) fn located(&self) -> Answer {
        let newest = &self.collected;
        Answer::Located(locate(&newest.pipeline, &newest.frames, &newest.writers))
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
