//! Two blocks of the tests beside the built-ins: one that waits, and one that ends its process.

use std::path::PathBuf;
use std::time::Duration;
use std::{process, thread};

use polaroid_core::registry::{Entry, block};
use polaroid_core::{Block, Input, Refusal};
use polars::prelude::{DataFrame, IntoLazy, LazyFrame};
use schemars::JsonSchema;
use serde::Deserialize;

/// Gives no rows, once the file `until` is there: a check that takes as long as a test says.
#[derive(Deserialize, JsonSchema)]
struct Waits {
    until: PathBuf,
}

/// Ends the process that checks it, as a plugin that crashes does.
#[derive(Deserialize, JsonSchema)]
struct Dies {}

impl Block<0, 1> for Waits {
    const INPUTS: [&'static str; 0] = [];
    const OUTPUTS: [&'static str; 1] = ["frame"];

    fn valid(&self) -> Result<(), Refusal> {
        while !self.until.exists() {
            thread::sleep(Duration::from_millis(2));
        }
        Ok(())
    }

    fn plan(
        &self,
        []: [Input; 0],
    ) -> Result<[LazyFrame; 1], Refusal> {
        Ok([DataFrame::empty().lazy()])
    }
}

impl Block<0, 1> for Dies {
    const INPUTS: [&'static str; 0] = [];
    const OUTPUTS: [&'static str; 1] = ["frame"];

    fn valid(&self) -> Result<(), Refusal> {
        process::exit(3)
    }

    fn plan(
        &self,
        []: [Input; 0],
    ) -> Result<[LazyFrame; 1], Refusal> {
        Ok([DataFrame::empty().lazy()])
    }
}

/// Returns the built-in blocks, and `waits` and `dies` beside them.
pub fn blocks() -> Vec<Entry> {
    let own = [
        block::<Waits, 0, 1>("waits"),
        block::<Dies, 0, 1>("dies"),
    ];
    polaroid_builtins::blocks()
        .into_iter()
        .chain(own)
        .collect()
}
