//! What the editor collects, and when: a whole Run, what Live shows, and Delay's wait.

use std::collections::HashSet;
use std::iter;
use std::sync::Arc;
use std::time::Duration;

use polaroid_core::{Document, FrameId, NodeId};
use polaroid_work::{Ask, Check, Want};

use super::message::NOTHING;
use super::{Editor, LEAST, MOST, STEP};
use crate::catalog::pictures;
use crate::toolbar::Stage;
use crate::{Card, Told, node};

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
    /// Makes Delay wait `steps` longer, or shorter where they are under none, within its bounds.
    pub(super) fn wait(
        &mut self,
        steps: i32,
    ) {
        let longer = STEP * steps.unsigned_abs();
        let wait = match steps > 0 {
            true => self.delay + longer,
            false => self
                .delay
                .saturating_sub(longer),
        };
        self.delay = wait.clamp(LEAST, MOST);
    }

    /// Returns the frames and the writers of a whole Run of the file, once it is checked and while
    /// no collect is out: every kept frame, every frame ticked inside a group card, and every
    /// writer, but those of a node that is stopped or reads one that is. A file with a fault has
    /// no writer to ask.
    fn whole(&self) -> Option<(Vec<FrameId>, Vec<NodeId>)> {
        let check = self
            .told
            .check
            .as_ref()
            .filter(|_| self.stage() == Stage::Run)?;
        let stopped = stopped(&self.document, &self.told);
        let ticks = &self.chosen.ticked;
        // a node has the path the check knows it by now, whatever it was when it was ticked
        let ticked: Vec<FrameId> = check
            .nodes
            .keys()
            .flat_map(|path| {
                ticks
                    .iter()
                    .filter_map(move |ticked| {
                        let frame = FrameId::new(path.clone(), &ticked.1);
                        let tick = self
                            .keys
                            .tick(&self.document, &self.told, &frame)?;
                        (tick == *ticked).then_some(frame)
                    })
            })
            .collect();
        let frames = self
            .document
            .keep
            .iter()
            .chain(&ticked)
            .filter(|frame| !stopped.contains(&frame.node));
        let writers = check
            .writers
            .iter()
            .flatten()
            .filter(|writer| !stopped.contains(writer));
        let (frames, writers) = (frames.cloned(), writers.cloned());
        Some((frames.collect(), writers.collect()))
    }

    /// Returns a whole Run of the file, if there is one to ask now; where nothing is to be
    /// collected or written it says so.
    pub(super) fn run(&mut self) -> Option<Ask> {
        let (frames, writers) = self.whole()?;
        if !frames.is_empty() || !writers.is_empty() {
            return Some(self.collect(frames, writers));
        }
        // a fault is at the foot already, and what is said there may be said nowhere else
        if let Some(Check { writers: Ok(_), .. }) = &self.told.check {
            self.said
                .get_or_insert_with(|| NOTHING.to_owned());
        }
        None
    }

    /// Checks whether `frames` were collected and `writers` asked already of the file as it stands.
    fn is_collected(
        &self,
        frames: &[FrameId],
        writers: &[NodeId],
    ) -> bool {
        let Some(held) = self
            .told
            .of(self.revision)
        else {
            return frames.is_empty() && writers.is_empty();
        };
        let (gave, asked) = (&held.frames, &held.writers);
        frames
            .iter()
            .all(|frame| gave.contains_key(frame))
            && writers
                .iter()
                .all(|writer| asked.contains(writer))
    }

    /// Returns the column of pictures that the block of the node of `frame` draws, if any.
    fn drawn(
        &self,
        frame: &FrameId,
    ) -> Option<&'static str> {
        let known = self
            .told
            .known
            .as_ref();
        pictures(&node(&self.document, known, &frame.node)?.block)
    }

    /// Returns what Live collects now: the kept frames that open cards show, once the file is
    /// checked, unless all of them were collected of it already.
    pub(super) fn live(&mut self) -> Option<Ask> {
        let is_due = self.mode == Mode::Live && self.stage() == Stage::Run;
        let stopped = stopped(&self.document, &self.told);
        let mut frames: Vec<FrameId> = self
            .shown
            .cards
            .values()
            .filter(|card| card.is_open)
            .filter_map(Card::shown)
            .filter(|output| output.is_kept)
            .filter_map(|output| output.path.clone())
            .filter(|frame| !stopped.contains(&frame.node))
            .collect();
        // a kept plot only read by a frame asked would be collected whole, every row of it drawn
        let plots = self
            .document
            .keep
            .iter()
            .filter(|frame| {
                self.drawn(frame)
                    .is_some()
                    && !stopped.contains(&frame.node)
            })
            .filter(|frame| !frames.is_empty() && !frames.contains(frame));
        frames.extend(Vec::from_iter(plots.cloned()));
        let is_new = !self.is_collected(&frames, &[]);
        (is_due && is_new).then(|| self.collect(frames, Vec::new()))
    }

    /// Returns how long Delay waits now, and for which file: the one that stands, while a whole Run
    /// of it would ask for what was not collected yet.
    pub fn waits(&self) -> Option<(Duration, u64)> {
        let (frames, writers) = self.whole()?;
        let is_due = self.mode == Mode::Delay && !self.is_collected(&frames, &writers);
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
        // the frame of a plot comes without its pictures, of which a gallery asks one at a time
        let want = |frame: FrameId| Want {
            without: Vec::from_iter(
                self.drawn(&frame)
                    .map(str::to_owned),
            ),
            frame,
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

/// Returns the paths of the nodes that a collect leaves out, by the check that was `told`: each
/// that is stopped or under a group card that is, and all that read one of them.
fn stopped(
    document: &Document,
    told: &Told,
) -> HashSet<NodeId> {
    let known = told.known.as_ref();
    let is_stopped = |path: &str| {
        let at = node(document, known, &path.into());
        at.is_some_and(|node| node.ui["stopped"] == true)
    };
    let out = |path: &str| {
        let ends = iter::once(path.len()).chain(
            path.match_indices('/')
                .map(|(end, _)| end),
        );
        ends.filter_map(|end| path.get(..end))
            .any(is_stopped)
    };
    let mut stopped = HashSet::new();
    let found = told
        .check
        .iter()
        .flat_map(|check| &check.nodes);
    // a check lists each node after those it reads
    for (path, found) in found {
        let reads = found
            .inputs
            .iter()
            .flatten()
            .any(|frame| stopped.contains(&frame.node));
        if reads || out(path.as_str()) {
            stopped.insert(path.clone());
        }
    }
    stopped
}
