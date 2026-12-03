//! A program that is its own worker: started by `Child::start`, it serves its blocks on its pipes.

#[path = "blocks.rs"]
mod blocks;

use std::process::ExitCode;

use polaroid_work::{Worker, as_child};

/// Serves as a worker where it was started as one, which is all this program is for.
fn main() -> ExitCode {
    let worker = || Worker::new(blocks::blocks(), Err("the tests have no user".to_owned()));
    match as_child(worker) {
        Some(Ok(())) => ExitCode::SUCCESS,
        Some(Err(why)) => {
            eprintln!("{why}");
            ExitCode::FAILURE
        }
        None => {
            eprintln!("this program is the worker of polaroid_work's tests, and nothing else");
            ExitCode::FAILURE
        }
    }
}
