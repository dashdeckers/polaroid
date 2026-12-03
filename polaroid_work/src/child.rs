//! A worker in a child process: questions go down a pipe, answers come up one.

use std::io::{self, BufReader, Write};
use std::path::Path;
use std::process::{self, ChildStdout, Command, Stdio};
use std::sync::mpsc::{self, Sender};
use std::{env, thread};

use crate::answer::Answer;
use crate::ask::Ask;
use crate::serve::serve;
use crate::wire::{receive, send};
use crate::worker::Worker;

/// The variable a program finds set where it was started as a worker.
const CHILD: &str = "POLAROID_CHILD";

/// A worker in a child process, which ends with this value, whatever it is doing.
pub struct Child {
    process: process::Child,
    asks: Sender<Ask>,
}

/// The answers of a child as they come up its pipe; they end when the child does.
pub struct Answers(BufReader<ChildStdout>);

impl Child {
    /// Starts `program` as a worker of its own blocks, which `as_child` makes of it.
    pub fn start(program: &Path) -> Result<(Child, Answers), String> {
        let mut process = Command::new(program)
            .env(CHILD, "1")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .map_err(|e| {
                format!(
                    "`{}` could not be started as a worker: {e}",
                    program.display()
                )
            })?;
        let unpiped = "a worker was started without its pipes";
        let mut down = process
            .stdin
            .take()
            .ok_or(unpiped)?;
        let up = process
            .stdout
            .take()
            .ok_or(unpiped)?;
        let (asks, queued) = mpsc::channel::<Ask>();
        // a large file is written on this thread, so asking never holds the one that asks
        thread::spawn(move || {
            for mut ask in queued {
                let sent = send(&mut down, &mut ask).is_ok() && down.flush().is_ok();
                if !sent {
                    break;
                }
            }
        });
        Ok((Child { process, asks }, Answers(BufReader::new(up))))
    }

    /// Asks `ask`; where the child has ended it is not asked, and the end of the answers says so.
    pub fn ask(
        &self,
        ask: Ask,
    ) {
        self.asks
            .send(ask)
            .ok();
    }
}

impl Drop for Child {
    fn drop(&mut self) {
        self.process
            .kill()
            .and_then(|()| self.process.wait())
            .ok();
    }
}

impl Iterator for Answers {
    type Item = Result<Answer, String>;

    fn next(&mut self) -> Option<Result<Answer, String>> {
        receive(&mut self.0).transpose()
    }
}

/// Serves `worker` on the standard streams where this process was started by `Child::start`.
pub fn as_child(worker: impl FnOnce() -> Worker) -> Option<Result<(), String>> {
    env::var_os(CHILD)?;
    Some(serve(worker(), BufReader::new(io::stdin()), io::stdout()))
}
