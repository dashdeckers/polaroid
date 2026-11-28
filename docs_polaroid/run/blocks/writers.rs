//! The runner's test blocks that write with their own code.

use std::fs::File;
use std::io::Write as _;
use std::path::Path;

use polaroid_core::{Block, Directory, Fault, Input, Pipeline, Refusal, Write, WriteFiles};
use polaroid_run::{Mode, Output, run};
use polars::prelude::*;
use schemars::JsonSchema;
use serde::Deserialize;

use super::note;

/// Writes its rows as CSV, and notes the rows of each call of `write` under its name.
#[derive(Deserialize, JsonSchema)]
pub struct Noted {
    pub path: String,
    pub name: String,
}

/// Writes nothing itself: its `write` runs an empty pipeline into `output`, refusing if that fails.
#[derive(Deserialize, JsonSchema)]
pub struct Reruns {
    pub path: String,
    pub output: String,
    pub pipeline: String,
}

/// Creates each of `names` in its directory, with the name as its text.
#[derive(Deserialize, JsonSchema)]
pub struct Makes {
    pub directory: String,
    pub names: Vec<String>,
}
impl Block for Noted {
    const INPUTS: [&'static str; 1] = ["frame"];
    const OUTPUTS: [&'static str; 1] = ["frame"];

    fn plan(
        &self,
        [input]: [Input; 1],
    ) -> Result<[LazyFrame; 1], Refusal> {
        Ok([input.frame])
    }
}

impl Write for Noted {
    fn target(&self) -> &Path {
        Path::new(&self.path)
    }

    fn write(
        &self,
        mut rows: DataFrame,
        to: File,
    ) -> Result<(), Refusal> {
        note(&self.name, rows.height());
        Ok(CsvWriter::new(to).finish(&mut rows)?)
    }
}

impl Block for Reruns {
    const INPUTS: [&'static str; 1] = ["frame"];
    const OUTPUTS: [&'static str; 1] = ["frame"];

    fn plan(
        &self,
        [input]: [Input; 1],
    ) -> Result<[LazyFrame; 1], Refusal> {
        Ok([input.frame])
    }
}

impl Write for Reruns {
    fn target(&self) -> &Path {
        Path::new(&self.path)
    }

    fn write(
        &self,
        _: DataFrame,
        _: File,
    ) -> Result<(), Refusal> {
        let refused = |fault: Fault| Refusal::of(fault.why);
        let output = Output::open(Path::new(&self.output), Path::new(&self.pipeline));
        run(
            &Pipeline::default(),
            &[],
            &[],
            &output.map_err(refused)?,
            Mode::Swap,
        )
        .map_err(refused)?;
        Ok(())
    }
}

impl Block for Makes {
    const INPUTS: [&'static str; 1] = ["frame"];
    const OUTPUTS: [&'static str; 1] = ["frame"];

    fn plan(
        &self,
        [input]: [Input; 1],
    ) -> Result<[LazyFrame; 1], Refusal> {
        Ok([input.frame])
    }
}

impl WriteFiles for Makes {
    fn target(&self) -> &Path {
        Path::new(&self.directory)
    }

    fn write(
        &self,
        _: DataFrame,
        to: &dyn Directory,
    ) -> Result<(), Refusal> {
        for name in &self.names {
            let mut file = to.create(Path::new(name))?;
            write!(file, "{name}").map_err(|e| Refusal::of(e.to_string()))?;
        }
        Ok(())
    }
}
