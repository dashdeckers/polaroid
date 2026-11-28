//! The log of a run: each line with the seconds since the command started, kept until it opens.

use std::fs::File;
use std::io::Write;
use std::mem;
use std::path::PathBuf;
use std::time::Instant;

use polaroid_core::Fault;
use polaroid_run::Output;

use crate::print;

/// The log of a run, written into `.polaroid_run/log` of the output directory once it is open.
pub struct Log {
    start: Instant,
    to: To,
}

/// The place of a log's lines: kept until it opens, then in it, or nowhere after an error.
enum To {
    Waiting(Vec<String>),
    Open(File, PathBuf),
    Lost,
}

impl Log {
    /// Starts a log with no file yet, whose seconds count from now.
    #[expect(
        clippy::disallowed_methods,
        reason = "a log counts its seconds from its start"
    )]
    pub fn new() -> Log {
        Log {
            start: Instant::now(),
            to: To::Waiting(Vec::new()),
        }
    }

    /// Returns the seconds since the log started.
    pub fn seconds(&self) -> f64 {
        self.start
            .elapsed()
            .as_secs_f64()
    }

    /// Writes `text` with the seconds since the start, or keeps it until the log opens.
    pub fn line(
        &mut self,
        text: &str,
    ) {
        let line = format!("{:9.3} {text}\n", self.seconds());
        match &mut self.to {
            To::Waiting(lines) => lines.push(line),
            To::Open(..) => self.write(&line),
            To::Lost => {}
        }
    }

    /// Prints `text` on the error output and writes it into the log too.
    pub fn tell(
        &mut self,
        text: &str,
    ) {
        print::err(text);
        self.line(text);
    }

    /// Opens the log of `output` and writes the lines kept so far; any error stops the command.
    pub fn open(
        &mut self,
        output: &Output,
    ) -> Result<(), Fault> {
        let file = output.log()?;
        let directory = output
            .directory()
            .to_path_buf();
        let kept = mem::replace(&mut self.to, To::Open(file, directory));
        if let To::Waiting(lines) = kept {
            for line in lines {
                self.write(&line);
            }
        }
        Ok(())
    }

    /// Writes `line` into the open log, or says once that it cannot and writes no more.
    fn write(
        &mut self,
        line: &str,
    ) {
        if let To::Open(file, directory) = &mut self.to
            && let Err(e) = file.write_all(line.as_bytes())
        {
            print::err(&format!(
                "the log in `{}` cannot be written: {e}; the run goes on without it",
                directory.display()
            ));
            self.to = To::Lost;
        }
    }
}
