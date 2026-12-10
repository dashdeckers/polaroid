//! The status a command ends with, and printing that never panics, not even into a closed pipe.

use std::io::{ErrorKind, Write, stderr, stdout};
use std::process::ExitCode;

/// The status a command ends with: 0 done, 1 the file has faults, 2 used wrongly, 3 it failed.
pub enum Status {
    Done = 0,
    Faults = 1,
    Wrong = 2,
    Failed = 3,
}

impl From<Status> for ExitCode {
    fn from(status: Status) -> ExitCode {
        ExitCode::from(status as u8)
    }
}

/// Writes `text` and a newline on the standard output; only a closed pipe is no failure.
pub fn out(text: &str) -> Status {
    match writeln!(stdout().lock(), "{text}") {
        Err(e) if e.kind() != ErrorKind::BrokenPipe => {
            err(&format!("the standard output cannot be written: {e}"));
            Status::Failed
        }
        _ => Status::Done,
    }
}

/// Writes `text` and a newline on the error output, and ignores any error.
pub fn err(text: &str) {
    writeln!(stderr().lock(), "{text}").ok();
}

/// Returns the version line: the release, and the version of Polars that pipeline files are for.
pub fn version() -> String {
    let release = env!("CARGO_PKG_VERSION");
    format!("polaroid {release} for Polars {}", polars::VERSION)
}
