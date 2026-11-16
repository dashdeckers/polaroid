//! The command line of polaroid: one binary that checks and runs pipeline files.

mod args;
mod check;
mod hand_over;
mod log;
mod opened;
mod print;
mod run;

use std::process::ExitCode;

use polaroid_core::Registry;

use crate::args::{Command, USAGE};
use crate::print::Status;

/// Makes the registry of the built-in blocks once, and does what the arguments ask with it.
fn main() -> ExitCode {
    let registry = Registry::new(polaroid_builtins::blocks());
    let arguments: Vec<_> = std::env::args_os()
        .skip(1)
        .collect();
    let status = match args::parse(&arguments) {
        Ok(Command::Run {
            file,
            locate,
            verbose,
        }) => run::run(&file, locate, verbose, &registry),
        Ok(Command::Check { file }) => check::check(&file, &registry),
        Ok(Command::HandOver { file }) => hand_over::hand_over(&file, &registry),
        Ok(Command::Help) => {
            print::out(USAGE);
            Status::Done
        }
        Ok(Command::Version) => {
            print::out(&format!("polaroid for Polars {}", polars::VERSION));
            Status::Done
        }
        Err(wrong) => {
            print::err(&wrong);
            print::err(USAGE);
            Status::Wrong
        }
    };
    status.into()
}
