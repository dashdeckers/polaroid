//! The log as the program writes it: begun with the session, a line at a time.

use std::time::Instant;

use jiff::Zoned;
use polaroid_work::Ask;

use super::Window;
use crate::{Log, log};

/// Returns the log of a session that begins now, named after the time the system's clock reads.
#[expect(
    clippy::disallowed_methods,
    reason = "the program reads the clock: a log is named after when its session began"
)]
pub(super) fn begun() -> Log {
    let (stamp, start) = (Zoned::now().strftime("%Y-%m-%d_%H-%M-%S"), Instant::now());
    let mut log = Log::new(stamp.to_string(), start);
    let first = format!("the editor of polaroid for Polars {}", polars::VERSION);
    log.write(start, [first], None);
    log
}

/// Returns what the clock reads now.
#[expect(
    clippy::disallowed_methods,
    reason = "the program reads the clock: a line of the log says when it was written, and \
              the editor is told how long each rerun of Live took"
)]
pub(super) fn now() -> Instant {
    Instant::now()
}

impl Window {
    /// Writes into the log what was `said` of a message, and each question it led to, and
    /// tells the editor what the clock reads.
    pub(super) fn note(
        &mut self,
        said: Vec<String>,
        asks: &[Ask],
    ) {
        let now = now();
        self.editor
            .clocked(now.duration_since(self.opened));
        let lines = said
            .into_iter()
            .chain(
                asks.iter()
                    .map(log::asked),
            );
        let output = self.editor.output();
        self.log
            .write(now, lines, output.as_deref());
    }
}
