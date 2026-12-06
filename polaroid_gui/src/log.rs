//! The log of a session: a line for each command, question and answer, in the output directory.

mod line;

use std::fs::{self, File, OpenOptions};
use std::io::Write;
use std::path::Path;
use std::time::Instant;

use polaroid_core::POLAROID_DIRECTORY;

pub use self::line::{asked, told};

/// The log of a session with one file: its lines wait until there is a place to write them.
pub struct Log {
    /// When the session began, as the file of the log is named.
    stamp: String,
    start: Instant,
    waiting: Vec<String>,
    file: Option<File>,
}

impl Log {
    /// How many logs a directory keeps, and how many lines wait for a place: the newest ones.
    pub const KEPT: usize = 10;
    pub const WAITING: usize = 1000;

    /// Starts the log of a session begun at `start`, which the clock read as `stamp`.
    pub fn new(
        stamp: String,
        start: Instant,
    ) -> Log {
        Log {
            stamp,
            start,
            waiting: Vec::new(),
            file: None,
        }
    }

    /// Writes `lines` with the seconds since the session began, once `output` is polaroid's.
    pub fn write(
        &mut self,
        now: Instant,
        lines: impl IntoIterator<Item = String>,
        output: Option<&Path>,
    ) {
        let seconds = now
            .duration_since(self.start)
            .as_secs_f64();
        let lines: Vec<_> = lines
            .into_iter()
            .map(|line| format!("{seconds:9.3} {line}\n"))
            .collect();
        // most of what happens is no line, and nothing is looked up or written for it
        if lines.is_empty() {
            return;
        }
        self.waiting
            .extend(lines);
        let over = self
            .waiting
            .len()
            .saturating_sub(Log::WAITING);
        self.waiting
            .drain(..over);
        if self.file.is_none() {
            self.file = output.and_then(|output| opened(output, &self.stamp));
        }
        // a log that cannot be written is opened again for the next lines, and these wait
        let written = self
            .file
            .as_mut()
            .map(|file| {
                file.write_all(
                    self.waiting
                        .concat()
                        .as_bytes(),
                )
            });
        match written {
            Some(Ok(())) => self.waiting.clear(),
            Some(Err(_)) => self.file = None,
            None => {}
        }
    }
}

/// Opens the log `stamp` among the logs of `output`, and lets go of all but the newest there.
fn opened(
    output: &Path,
    stamp: &str,
) -> Option<File> {
    let mark = output.join(POLAROID_DIRECTORY);
    // a log makes no output directory: it waits for the Run that does
    fs::symlink_metadata(&mark)
        .ok()
        .filter(fs::Metadata::is_dir)?;
    let logs = mark.join("logs");
    fs::create_dir_all(&logs).ok()?;
    let file = OpenOptions::new()
        .create(true)
        .append(true)
        .open(logs.join(format!("{stamp}.log")))
        .ok()?;
    // a log is named after its time, so the order of the names is that of the sessions
    let mut old: Vec<_> = fs::read_dir(&logs)
        .ok()?
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| path.extension() == Some("log".as_ref()))
        .collect();
    old.sort();
    let over = old
        .len()
        .saturating_sub(Log::KEPT);
    for path in old
        .iter()
        .take(over)
    {
        let _ = fs::remove_file(path);
    }
    Some(file)
}
