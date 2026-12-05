//! What the editor collects, and when: a whole Run, what Live shows, and Delay's wait.

use std::collections::HashSet;
use std::sync::Arc;
use std::time::Duration;

use polaroid_core::{Document, FrameId, Node, NodeId};
use polaroid_work::{Ask, Want};

use super::{Editor, LEAST, STEP};
use crate::Card;
use crate::toolbar::Stage;

/// When a file that is checked is collected.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Mode {
    /// At once, what the open cards show of kept frames; nothing is written.
    Live,
    /// As a whole Run, once no edit came for the wait.
    Delay,
    /// By the button alone, as at every start.
    #[default]
    Manual,
}

impl Editor {
    /// Makes Delay wait `steps` longer, or shorter where they are under none, and never too short.
    pub(super) fn wait(
        &mut self,
        steps: i32,
    ) {
        let longer = STEP * steps.unsigned_abs();
        self.delay = match steps > 0 {
            true => self.delay + longer,
            false => self
                .delay
                .saturating_sub(longer)
                .max(LEAST),
        };
    }

    /// Returns a whole Run of the file, once it is checked and while no collect is out: every
    /// kept frame and every writer, but those of a node that is stopped or reads one that is.
    pub(super) fn run(&mut self) -> Option<Ask> {
        let check = self
            .told
            .check
            .as_ref()
            .filter(|_| self.stage() == Stage::Run)?;
        let stopped = stopped(&self.document);
        let frames = self
            .document
            .keep
            .iter()
            .filter(|frame| !stopped.contains(&frame.node));
        let writers = check
            .writers
            .iter()
            .filter(|writer| !stopped.contains(writer));
        let (frames, writers) = (frames.cloned(), writers.cloned());
        Some(self.collect(frames.collect(), writers.collect()))
    }

    /// Returns what Live collects now: the kept frames that open cards show, once the file is
    /// checked, unless just these were asked of it already.
    pub(super) fn live(&mut self) -> Option<Ask> {
        let is_due = self.mode == Mode::Live && self.stage() == Stage::Run;
        let stopped = stopped(&self.document);
        let frames: Vec<FrameId> = self
            .shown
            .cards
            .values()
            .filter(|card| card.is_open)
            .filter_map(Card::shown)
            .filter(|output| output.is_kept && !stopped.contains(&output.frame.node))
            .map(|output| output.frame.clone())
            .collect();
        let is_new = self.ran != Some((self.revision, frames.clone()));
        (is_due && is_new && !frames.is_empty()).then(|| self.collect(frames, Vec::new()))
    }

    /// Returns how long Delay waits now, and for which file: the one that stands, once it is
    /// checked, unless a collect of it was asked already.
    pub fn waits(&self) -> Option<(Duration, u64)> {
        let is_run = self
            .ran
            .as_ref()
            .is_some_and(|(revision, _)| *revision == self.revision);
        let is_due = self.mode == Mode::Delay && self.stage() == Stage::Run && !is_run;
        is_due.then_some((self.delay, self.revision))
    }

    /// Returns a collect of `frames` and by `writers` of the file as it stands, which is out
    /// from now.
    fn collect(
        &mut self,
        frames: Vec<FrameId>,
        writers: Vec<NodeId>,
    ) -> Ask {
        self.is_collecting = true;
        self.ran = Some((self.revision, frames.clone()));
        let want = |frame| Want {
            frame,
            without: Vec::new(),
        };
        Ask::Collect {
            revision: self.revision,
            document: Arc::clone(&self.document),
            frames: frames
                .into_iter()
                .map(want)
                .collect(),
            facts: Vec::new(),
            writers,
            is_handed_over: false,
        }
    }
}

/// Returns the nodes of `document` that a collect leaves out: those stopped, and all that read
/// them.
fn stopped(document: &Document) -> HashSet<NodeId> {
    let is_stopped = |node: &&Node| node.ui["stopped"] == true;
    let mut stopped: HashSet<NodeId> = document
        .nodes
        .iter()
        .filter(is_stopped)
        .map(|node| node.id.clone())
        .collect();
    // the nodes of a file stand in any order, so this is done until no more is found
    loop {
        let below: Vec<NodeId> = document
            .nodes
            .iter()
            .filter(|node| !stopped.contains(&node.id))
            .filter(|node| {
                node.inputs
                    .iter()
                    .flatten()
                    .any(|frame| stopped.contains(&frame.node))
            })
            .map(|node| node.id.clone())
            .collect();
        if below.is_empty() {
            return stopped;
        }
        stopped.extend(below);
    }
}
