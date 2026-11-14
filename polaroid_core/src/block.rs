//! Blocks: a type whose fields are a node's args, with its inputs, its outputs and its plan.

mod sink;
mod write;

use std::path::{Path, PathBuf};

use glob::Pattern;
use polars::prelude::{LazyFrame, SchemaRef};
use schemars::JsonSchema;
use serde::de::DeserializeOwned;

pub use self::sink::Sink;
pub use self::write::{Directory, Write, WriteFiles};
use crate::fault::Refusal;

/// A type whose fields are a node's args; it has `N` inputs and `M` outputs.
pub trait Block<const N: usize = 1, const M: usize = 1>:
    DeserializeOwned + JsonSchema + Send + Sync + 'static
{
    /// The name of each input.
    const INPUTS: [&'static str; N];
    /// The name of each output.
    const OUTPUTS: [&'static str; M];

    /// Refuses args that break a rule of the block, judged on the args alone.
    fn valid(&self) -> Result<(), Refusal> {
        Ok(())
    }

    /// Returns the files the block reads, which the core joins to the pipeline's directory.
    fn reads(&mut self) -> Vec<&mut PathBuf> {
        Vec::new()
    }

    /// Returns a plan for each output, given the plan and the columns of each input.
    fn plan(
        &self,
        inputs: [Input; N],
    ) -> Result<[LazyFrame; M], Refusal>;
}

/// One input of `plan`: a plan and its columns.
pub struct Input {
    pub frame: LazyFrame,
    pub columns: SchemaRef,
}

/// Joins `directory` and `source`, escaping the directory if `source` is a glob; keeps a `~` path.
pub fn read_from(
    directory: &Path,
    source: &Path,
) -> PathBuf {
    if source.starts_with("~") {
        source.to_path_buf()
    } else if globbed(source) {
        PathBuf::from(Pattern::escape(&directory.to_string_lossy())).join(source)
    } else {
        directory.join(source)
    }
}

/// Checks whether Polars reads `path` as a glob: it has a `*`, a `?` or a `[`.
pub fn globbed(path: &Path) -> bool {
    path.to_string_lossy()
        .contains(['*', '?', '['])
}
