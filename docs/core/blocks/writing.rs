//! The tests' blocks that write: one through Polars, one with its own code.

use std::fs::OpenOptions;
use std::path::Path;

use polaroid_core::{Block, Input, Refusal, Sink, Write};
use polars::prelude::*;
use schemars::JsonSchema;
use serde::Deserialize;

/// Writes its frame to a CSV file through Polars, and hands the frame on.
#[derive(Deserialize, JsonSchema)]
pub struct SaveCsv {
    pub path: String,
}

/// Writes its frame to a CSV file with its own code, and refuses a negative `n`.
#[derive(Deserialize, JsonSchema)]
pub struct WriteCsv {
    pub path: String,
    /// Adds the rows to the end of the file, which it then reads as well.
    #[serde(default)]
    pub append: bool,
}

impl Block for SaveCsv {
    const INPUTS: [&'static str; 1] = ["frame"];
    const OUTPUTS: [&'static str; 1] = ["frame"];

    fn plan(
        &self,
        [input]: [Input; 1],
    ) -> Result<[LazyFrame; 1], Refusal> {
        Ok([input.frame])
    }
}

impl Sink for SaveCsv {
    fn target(&self) -> &Path {
        Path::new(&self.path)
    }

    fn sink(
        &self,
        input: Input,
        to: SinkTarget,
    ) -> Result<LazyFrame, Refusal> {
        let destination = SinkDestination::File { target: to };
        let format = FileWriteFormat::Csv(CsvWriterOptions::default());
        Ok(input
            .frame
            .sink(destination, format, UnifiedSinkArgs::default())?)
    }
}

impl Block for WriteCsv {
    const INPUTS: [&'static str; 1] = ["frame"];
    const OUTPUTS: [&'static str; 1] = ["frame"];

    fn reads(&self) -> Vec<&Path> {
        match self.append {
            true => vec![Path::new(&self.path)],
            false => Vec::new(),
        }
    }

    fn plan(
        &self,
        [input]: [Input; 1],
    ) -> Result<[LazyFrame; 1], Refusal> {
        Ok([input.frame])
    }
}

impl Write for WriteCsv {
    fn target(&self) -> &Path {
        Path::new(&self.path)
    }

    fn write(
        &self,
        mut rows: DataFrame,
    ) -> Result<(), Refusal> {
        let negative = rows
            .column("n")?
            .i64()?
            .iter()
            .position(|n| n.is_some_and(|n| n < 0));
        if let Some(row) = negative {
            let why = "a negative `n` is not written";
            return Err(Refusal {
                row: Some(row),
                ..Refusal::of(why)
            });
        }
        let file = OpenOptions::new()
            .create(true)
            .write(true)
            .append(self.append)
            .truncate(!self.append)
            .open(&self.path)
            .map_err(|e| Refusal::of(e.to_string()))?;
        Ok(CsvWriter::new(file).finish(&mut rows)?)
    }
}
