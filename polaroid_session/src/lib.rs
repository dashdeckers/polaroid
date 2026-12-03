//! The editor's session: the rows of the file's kept frames, kept between edits while current.

mod above;
mod stamp;

use std::collections::{HashMap, HashSet};
use std::slice;

use polaroid_core::{Fault, FrameId, NodeId, Pipeline, Stage};
use polaroid_run::collect_with;
use polars::prelude::{DataFrame, PlSmallStr};

use self::above::{Above, Now, seen};

/// The rows of the file's kept frames, each with what it was computed from.
#[derive(Default)]
pub struct Session {
    kept: HashMap<FrameId, Kept>,
}

/// A kept frame's rows, and the nodes and files above it as they were before it was collected.
struct Kept {
    rows: DataFrame,
    above: Above,
}

impl Kept {
    /// Checks that the file keeps `frame`, its record is that of `now`, its columns the check's.
    fn is_current(
        &self,
        pipeline: &Pipeline,
        frame: &FrameId,
        now: &Now,
    ) -> bool {
        pipeline
            .kept()
            .contains(frame)
            && Above::of(pipeline, frame, now).is_some_and(|above| above == self.above)
            && pipeline
                .columns(frame)
                .is_ok_and(|columns| *self.rows.schema() == columns)
    }
}

impl Session {
    /// Returns each frame asked, less the columns `without` names, and if a collect ran unshared.
    pub fn preview(
        &mut self,
        pipeline: &Pipeline,
        frames: &[FrameId],
        without: &HashMap<FrameId, Vec<PlSmallStr>>,
    ) -> (Vec<Result<DataFrame, Fault>>, bool) {
        let asked: Vec<Result<FrameId, Fault>> = frames
            .iter()
            .map(|frame| {
                let frame = pipeline.led(frame)?;
                pipeline
                    .columns(&frame)
                    .map(|_| frame)
            })
            .collect();
        let now = self.now(pipeline, &asked);
        self.kept
            .retain(|frame, kept| kept.is_current(pipeline, frame, &now));
        let mut once = HashSet::new();
        let rest: Vec<FrameId> = asked
            .iter()
            .flatten()
            .filter(|frame| {
                !self
                    .kept
                    .contains_key(*frame)
                    && once.insert(*frame)
            })
            .cloned()
            .collect();
        let (fresh, unshared) = self.computed(pipeline, &rest, without, &now);
        let answers = asked
            .into_iter()
            .map(|frame| {
                let frame = frame?;
                match self
                    .kept
                    .get(&frame)
                {
                    Some(kept) => Ok(kept.rows.drop_many(
                        without
                            .get(&frame)
                            .into_iter()
                            .flatten()
                            .cloned(),
                    )),
                    None => fresh
                        .get(&frame)
                        .cloned()
                        .unwrap_or_else(|| Err(lost(&frame))),
                }
            })
            .collect();
        (answers, unshared)
    }

    /// Returns the rows of each kept frame, as the newest preview left them.
    pub fn kept(&self) -> HashMap<FrameId, DataFrame> {
        self.kept
            .iter()
            .map(|(frame, kept)| (frame.clone(), kept.rows.clone()))
            .collect()
    }

    /// Drops the rows of every kept frame.
    pub fn clear(&mut self) {
        self.kept.clear();
    }

    /// Returns the bytes of the kept rows, as Polars estimates each frame.
    pub fn size(&self) -> usize {
        self.kept
            .values()
            .map(|kept| {
                kept.rows
                    .estimated_size()
            })
            .sum()
    }

    /// Returns each node above the kept frames and the frames `asked` as it is now.
    fn now(
        &self,
        pipeline: &Pipeline,
        asked: &[Result<FrameId, Fault>],
    ) -> Now {
        let ids: Vec<NodeId> = self
            .kept
            .keys()
            .chain(
                asked
                    .iter()
                    .flatten(),
            )
            .map(|frame| frame.node.clone())
            .collect();
        seen(pipeline, &pipeline.upstream(&ids))
    }

    /// Collects `rest` from the kept rows, after a fault each alone: answers, if one ran unshared.
    fn computed(
        &mut self,
        pipeline: &Pipeline,
        rest: &[FrameId],
        without: &HashMap<FrameId, Vec<PlSmallStr>>,
        now: &Now,
    ) -> (HashMap<FrameId, Result<DataFrame, Fault>>, bool) {
        if rest.is_empty() {
            return (HashMap::new(), false);
        }
        let kept = self.kept();
        let mut unshared = false;
        let collected = collect_with(pipeline, rest, without, &kept, |level, rows, _, alone| {
            unshared |= alone;
            for (frame, rows) in level
                .iter()
                .zip(rows)
            {
                if let Some(above) = Above::of(pipeline, frame, now) {
                    let rows = rows.clone();
                    self.kept
                        .insert(frame.clone(), Kept { rows, above });
                }
            }
        });
        match (collected, rest) {
            (Ok((rows, last)), _) => {
                let fresh = rest
                    .iter()
                    .cloned()
                    .zip(
                        rows.into_iter()
                            .map(Ok),
                    )
                    .collect();
                (fresh, unshared | last)
            }
            (Err(fault), [frame]) => (HashMap::from([(frame.clone(), Err(fault))]), unshared),
            (Err(_), _) => {
                let mut fresh = HashMap::new();
                for frame in rest {
                    let (one, alone) =
                        self.computed(pipeline, slice::from_ref(frame), without, now);
                    fresh.extend(one);
                    unshared |= alone;
                }
                (fresh, unshared)
            }
        }
    }
}

/// Returns the fault of a frame asked whose rows did not come back, which is the session's error.
fn lost(frame: &FrameId) -> Fault {
    Fault::new(Stage::Run, format!("no rows came back for '{frame}'"))
}
