//! Blocks that make a frame and have no input: scans of files on this machine, and a table.

mod csv;
mod excel;
mod parquet;
mod table;

use std::collections::BTreeMap;
use std::path::{Component, Path, PathBuf};

use polaroid_core::{Pointer, Refusal, globbed};
use polars::prelude::{DataType, TimeZone};
use schemars::JsonSchema;
use serde::Deserialize;

pub use self::csv::ScanCsv;
pub use self::excel::ReadExcel;
pub use self::parquet::ScanParquet;
pub use self::table::Table;

/// The path a scan reads, with what the core's join hides: its names as written, and any glob.
#[derive(Deserialize, JsonSchema)]
#[serde(from = "PathBuf")]
#[schemars(inline)]
pub struct ScanPath {
    pub path: PathBuf,
    pub names: usize,
    pub pattern: bool,
}

impl From<PathBuf> for ScanPath {
    /// Reads `path` as written, counting its names and finding a `*`, a `?` or a `[` in it.
    fn from(path: PathBuf) -> ScanPath {
        ScanPath {
            names: names(&path).count(),
            pattern: globbed(&path),
            path,
        }
    }
}

impl ScanPath {
    /// Checks whether Polars reads the path as a glob: it has a glob character and `glob` is on.
    pub fn glob(
        &self,
        on: bool,
    ) -> bool {
        on && self.pattern
    }

    /// Returns the part of `file`, which the joined path lists, from the path as written on.
    pub fn written(
        &self,
        file: &Path,
    ) -> PathBuf {
        let above = names(&self.path)
            .count()
            .saturating_sub(self.names);
        names(file)
            .skip(above)
            .collect()
    }
}

/// Returns the names of `path`, each `.` left out.
fn names(path: &Path) -> impl Iterator<Item = Component<'_>> {
    path.components()
        .filter(|name| *name != Component::CurDir)
}

/// Returns true, the value of `glob` and of `has_header` when left out, as in Python.
fn yes() -> bool {
    true
}

/// Refuses a type in `schema_overrides` for a column that `has` does not find in the header.
fn lacks(
    types: &BTreeMap<String, DataType>,
    has: impl Fn(&str) -> bool,
) -> Result<(), Refusal> {
    match types
        .keys()
        .find(|name| !has(name))
    {
        Some(name) => Err(Refusal::at(
            Pointer::from("/schema_overrides")
                .join(name)
                .as_str(),
            format!("the file has no column `{name}`"),
        )),
        None => Ok(()),
    }
}

/// Refuses a type in `schema_overrides` whose time zone Polars cannot parse.
fn zoned(types: &BTreeMap<String, DataType>) -> Result<(), Refusal> {
    let unknown = types
        .iter()
        .find_map(|(name, dtype)| match dtype {
            DataType::Datetime(_, Some(zone))
                if TimeZone::opt_try_new(Some(zone.as_str())).is_err() =>
            {
                Some((name, zone))
            }
            _ => None,
        });
    match unknown {
        Some((name, zone)) => Err(Refusal::at(
            Pointer::from("/schema_overrides")
                .join(name)
                .as_str(),
            format!(
                "Polars knows no time zone `{zone}`; write one such as `UTC` or \
                 `Europe/Amsterdam`"
            ),
        )),
        None => Ok(()),
    }
}
