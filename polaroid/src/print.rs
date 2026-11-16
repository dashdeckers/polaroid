//! The status a command ends with, and printing that never panics, not even into a closed pipe.

use std::io::{Write, stderr, stdout};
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

/// Writes `text` and a newline on the standard output, and ignores any error.
pub fn out(text: &str) {
    writeln!(stdout().lock(), "{text}").ok();
}

/// Writes `text` and a newline on the error output, and ignores any error.
pub fn err(text: &str) {
    writeln!(stderr().lock(), "{text}").ok();
}
