//! A block that panics in the call its arg names, as a sink, a write or a write of many files.

use std::fs::File;
use std::path::{Path, PathBuf};

use polaroid_core::{Block, Directory, Input, Refusal, Sink, Write, WriteFiles};
use polars::prelude::*;
use schemars::JsonSchema;
use serde::{Deserialize, Deserializer};

/// Panics in the call its arg names, such as `deserialize`, `plan`, `format` or `write`.
#[derive(Deserialize, JsonSchema)]
pub struct Panics {
    pub during: Call,
}

/// The name of a call; reading it panics when it is `deserialize`.
#[derive(JsonSchema)]
pub struct Call(String);

impl<'de> Deserialize<'de> for Call {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Call, D::Error> {
        let call = String::deserialize(deserializer)?;
        if call == "deserialize" {
            panic!("deserialize broke");
        }
        Ok(Call(call))
    }
}

impl Panics {
    /// Panics if `call` is the call its arg names.
    fn breaks(
        &self,
        call: &str,
    ) {
        if self.during.0 == call {
            panic!("{call} broke");
        }
    }
}

impl Block for Panics {
    const INPUTS: [&'static str; 1] = ["frame"];
    const OUTPUTS: [&'static str; 1] = ["frame"];

    fn valid(&self) -> Result<(), Refusal> {
        self.breaks("valid");
        Ok(())
    }

    fn reads(&mut self) -> Vec<(&mut PathBuf, bool)> {
        self.breaks("reads");
        Vec::new()
    }

    fn plan(
        &self,
        [input]: [Input; 1],
    ) -> Result<[LazyFrame; 1], Refusal> {
        self.breaks("plan");
        Ok([input.frame])
    }
}

impl Sink for Panics {
    fn target(&self) -> &Path {
        self.breaks("target");
        Path::new("panics.csv")
    }

    fn format(&self) -> FileWriteFormat {
        self.breaks("format");
        FileWriteFormat::Csv(CsvWriterOptions::default())
    }
}

impl Write for Panics {
    fn target(&self) -> &Path {
        self.breaks("target");
        Path::new("panics.csv")
    }

    fn write(
        &self,
        _: DataFrame,
        _: File,
    ) -> Result<(), Refusal> {
        self.breaks("write");
        Ok(())
    }
}

impl WriteFiles for Panics {
    fn target(&self) -> &Path {
        self.breaks("target");
        Path::new("panics")
    }

    fn write(
        &self,
        _: DataFrame,
        _: &dyn Directory,
    ) -> Result<(), Refusal> {
        self.breaks("write");
        Ok(())
    }
}
