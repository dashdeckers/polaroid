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

/// The path a scan reads, and whether it is a glob as written, noted before the core joins it.
#[derive(Deserialize, JsonSchema)]
#[serde(from = "PathBuf")]
#[schemars(inline)]
pub struct ScanPath {
    pub path: PathBuf,
    pub glob: bool,
}

impl From<PathBuf> for ScanPath {
    /// Reads `path` as written, a glob if it has a `*`, a `?` or a `[`.
    fn from(path: PathBuf) -> ScanPath {
        ScanPath {
            glob: globbed(&path),
            path,
        }
    }
}
