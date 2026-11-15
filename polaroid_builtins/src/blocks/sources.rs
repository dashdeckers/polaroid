//! Blocks that make a frame and have no input: scans of files on this machine, and a table.

mod csv;
mod parquet;
mod table;

use std::path::PathBuf;

use polaroid_core::globbed;
use schemars::JsonSchema;
use serde::Deserialize;

pub use self::csv::ScanCsv;
pub use self::parquet::ScanParquet;
pub use self::table::Table;

/// The path a scan reads, and how many of its names are a pattern, counted before the core's join.
#[derive(Deserialize, JsonSchema)]
#[serde(from = "PathBuf")]
#[schemars(inline)]
pub struct ScanPath {
    pub path: PathBuf,
    pub pattern: usize,
}

impl From<PathBuf> for ScanPath {
    /// Reads `path` as written, counting its names from the first with a `*`, a `?` or a `[`.
    fn from(path: PathBuf) -> ScanPath {
        let names = path.components();
        let pattern = names
            .skip_while(|name| !globbed(name.as_ref()))
            .count();
        ScanPath { path, pattern }
    }
}

impl ScanPath {
    /// Checks whether Polars reads the path as a glob: it has a glob character and `glob` is on.
    pub fn glob(
        &self,
        on: bool,
    ) -> bool {
        on && self.pattern > 0
    }
}

/// Returns true, the value of `glob` and of `has_header` when left out, as in Python.
fn yes() -> bool {
    true
}
