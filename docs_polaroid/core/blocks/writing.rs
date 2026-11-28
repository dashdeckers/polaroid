//! The tests' blocks that write, a directory to write into, and Polars writing into an open file.

use std::fs::File;
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use polaroid_core::{Block, Directory, Input, Refusal, Sink, Write, WriteFiles, globbed};
use polars::io::utils::file::Writable;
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
    /// Files it reads as well, such as its own target.
    #[serde(default)]
    pub reads: Vec<PathBuf>,
}

/// Writes each `n` into a text file of its own in its directory, named after its row.
#[derive(Deserialize, JsonSchema)]
pub struct WriteEach {
    pub directory: String,
}

/// A directory in the temporary directory, made for one test and removed when it is dropped.
pub struct Scratch(pub PathBuf);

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

    fn format(&self) -> FileWriteFormat {
        FileWriteFormat::Csv(CsvWriterOptions::default())
    }
}

impl Block for WriteCsv {
    const INPUTS: [&'static str; 1] = ["frame"];
    const OUTPUTS: [&'static str; 1] = ["frame"];

    fn reads(&mut self) -> Vec<(&mut PathBuf, bool)> {
        self.reads
            .iter_mut()
            .map(|path| {
                let glob = globbed(path);
                (path, glob)
            })
            .collect()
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
        to: File,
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
        Ok(CsvWriter::new(to).finish(&mut rows)?)
    }
}

impl Block for WriteEach {
    const INPUTS: [&'static str; 1] = ["frame"];
    const OUTPUTS: [&'static str; 1] = ["frame"];

    fn plan(
        &self,
        [input]: [Input; 1],
    ) -> Result<[LazyFrame; 1], Refusal> {
        Ok([input.frame])
    }
}

impl WriteFiles for WriteEach {
    fn target(&self) -> &Path {
        Path::new(&self.directory)
    }

    fn write(
        &self,
        rows: DataFrame,
        to: &dyn Directory,
    ) -> Result<(), Refusal> {
        for (row, n) in rows
            .column("n")?
            .i64()?
            .iter()
            .enumerate()
        {
            let mut file = to.create(Path::new(&format!("{row}.txt")))?;
            write!(file, "{}", n.unwrap_or_default()).map_err(|e| Refusal::of(e.to_string()))?;
        }
        Ok(())
    }
}

impl Scratch {
    /// Makes a new empty directory in the temporary directory.
    pub fn new() -> Scratch {
        let path = crate::temporary().with_extension("");
        std::fs::create_dir(&path).ok();
        Scratch(path)
    }

    /// Returns the text of the file `name` in the directory, or nothing if it is not there.
    pub fn text(
        &self,
        name: &str,
    ) -> Option<String> {
        std::fs::read_to_string(self.0.join(name)).ok()
    }
}

impl Directory for Scratch {
    fn create(
        &self,
        name: &Path,
    ) -> Result<File, Refusal> {
        File::create(self.0.join(name)).map_err(|e| Refusal::of(e.to_string()))
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        std::fs::remove_dir_all(&self.0).ok();
    }
}

/// Collects `frame` into the open file `to` through Polars, in `format`, as a runner would.
pub fn sunk(
    frame: LazyFrame,
    format: FileWriteFormat,
    to: File,
) -> PolarsResult<()> {
    let writer = Arc::new(Mutex::new(Some(Writable::Local(to))));
    let target = SinkTarget::Dyn(SpecialEq::new(writer));
    frame
        .sink(
            SinkDestination::File { target },
            format,
            UnifiedSinkArgs::default(),
        )?
        .collect()
        .map(drop)
}
