//! How fast the file runs: how long each of the newest reruns of Live took and the newest Run
//! of all, by the program's clock.

use std::collections::VecDeque;
use std::time::Duration;

use super::{Editor, Mode};

/// How many reruns the rate is taken over: the newest.
const OVER: usize = 5;

/// How long the newest reruns of Live took, and the one under way.
#[derive(Default)]
pub struct Rate {
    /// When the rerun under way began; none while nothing is asked.
    from: Option<Duration>,
    /// The file of the newest collect that was shown whole.
    shown: Option<u64>,
    took: VecDeque<Duration>,
    /// How long the newest Run of all took, which Manual and Delay ask.
    whole: Option<Duration>,
}

impl Editor {
    /// Takes in that the window has been open for `now`, once what happened then was taken
    /// in. A rerun of Live begins when a change is asked about or the rerun before it ends
    /// with more to ask, a Run of all when it is asked, and each ends when all of its collect
    /// is shown, its pictures too.
    pub fn clocked(
        &mut self,
        now: Duration,
    ) {
        let is_out = self.is_collecting
            || !self
                .told
                .drawing
                .is_empty();
        let shown = self
            .told
            .collected
            .as_ref()
            .map(|collected| collected.revision)
            .filter(|_| !is_out);
        // only in Live does a change lead to a rerun by itself
        let is_live = self.mode == Mode::Live;
        let is_under_way = is_out || is_live && !self.is_checked();
        let rate = &mut self.rate;
        let ended = (shown.is_some() && shown != rate.shown).then_some(now);
        if ended.is_some() {
            rate.shown = shown;
            let took = rate
                .from
                .map(|began| now.saturating_sub(began));
            match is_live {
                true => rate
                    .took
                    .extend(took),
                false => rate.whole = took.or(rate.whole),
            }
            let over = rate
                .took
                .len()
                .saturating_sub(OVER);
            rate.took
                .drain(..over);
        }
        let began = ended
            .or(rate.from)
            .unwrap_or(now);
        rate.from = is_under_way.then_some(began);
    }

    /// Returns how many reruns a second Live managed over its newest ones, once it made one.
    pub fn rate(&self) -> Option<f32> {
        let took = &self.rate.took;
        let all: Duration = took.iter().sum();
        (self.mode == Mode::Live && !all.is_zero()).then(|| took.len() as f32 / all.as_secs_f32())
    }

    /// Returns how long the newest Run of all took, once one was shown whole.
    pub fn took(&self) -> Option<Duration> {
        self.rate.whole
    }
}
