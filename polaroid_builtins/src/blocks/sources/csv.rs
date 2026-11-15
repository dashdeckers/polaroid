//! `scan_csv`: CSV files read into a frame, every column text unless the node types it.

use std::collections::BTreeMap;
use std::num::NonZeroUsize;
use std::path::PathBuf;
use std::sync::Arc;

use polaroid_core::{Block, Input, Pointer, Refusal};
use polars::prelude::{
    CsvParseOptions,
    DataType,
    Field,
    LazyCsvReader,
    LazyFileListReader,
    LazyFrame,
    PlRefPath,
    Schema,
    TimeZone,
};
use schemars::JsonSchema;
use serde::Deserialize;

use super::{ScanPath, yes};
use crate::Filled;

/// Scans CSV files as one frame, every column text unless `schema_overrides` types it.
#[derive(Deserialize, JsonSchema)]
pub struct ScanCsv {
    /// The file, directory or glob it reads; a relative path starts at the pipeline's directory.
    pub path: ScanPath,
    /// Polars' options: the separator, quote, end of line and comment, nulls, the encoding.
    #[serde(default)]
    pub options: Filled<CsvParseOptions>,
    /// Reads `path` as a glob if it has a `*`, a `?` or a `[`; off, it reads it as plain text.
    #[serde(default = "yes")]
    pub glob: bool,
    /// True if the first line names the columns, else they are `column_1`, `column_2` and so on.
    #[serde(default = "yes")]
    pub has_header: bool,
    /// A type for each column it names; the reader parses the column's text as that type.
    #[serde(default)]
    pub schema_overrides: BTreeMap<String, DataType>,
}

/// The refusal of `try_parse_dates`, with the way to dates that a node has.
const DATES: &str = "every column is text unless typed, so no date is found: give the column \
                     the type `Date` or `Datetime` in `schema_overrides`";

impl ScanCsv {
    /// Returns Polars' reader of the options: every column text, every header of a glob read.
    fn reader(&self) -> Result<LazyCsvReader, Refusal> {
        let options = &self.options.0;
        Ok(
            LazyCsvReader::new(PlRefPath::try_from_path(&self.path.path)?)
                .with_glob(
                    self.path
                        .glob(self.glob),
                )
                .map_parse_options(|_| options.clone())
                .with_has_header(self.has_header)
                .with_infer_schema_length(Some(0))
                .with_infer_schema_files(NonZeroUsize::MAX),
        )
    }

    /// Refuses a type for a column the header lacks; Polars' own faults show at the columns.
    fn lacks(&self) -> Result<(), Refusal> {
        if self
            .schema_overrides
            .is_empty()
        {
            return Ok(());
        }
        let Ok(header) = self
            .reader()?
            .finish()
            .and_then(|mut frame| frame.collect_schema())
        else {
            return Ok(());
        };
        match self
            .schema_overrides
            .keys()
            .find(|name| !header.contains(name))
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
}

impl Block<0, 1> for ScanCsv {
    const INPUTS: [&'static str; 0] = [];
    const OUTPUTS: [&'static str; 1] = ["frame"];

    /// Refuses `try_parse_dates`, which finds no date in text, and a zone Polars cannot parse.
    fn valid(&self) -> Result<(), Refusal> {
        if self
            .options
            .0
            .try_parse_dates
        {
            return Err(Refusal::at("/options/try_parse_dates", DATES));
        }
        let unknown = self
            .schema_overrides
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

    fn reads(&mut self) -> Vec<(&mut PathBuf, bool)> {
        let glob = self
            .path
            .glob(self.glob);
        vec![(&mut self.path.path, glob)]
    }

    fn plan(
        &self,
        _: [Input; 0],
    ) -> Result<[LazyFrame; 1], Refusal> {
        self.lacks()?;
        let types = self
            .schema_overrides
            .iter()
            .map(|(name, dtype)| Field::new(name.into(), dtype.clone()));
        let reader = self
            .reader()?
            .with_dtype_overwrite(Some(Arc::new(Schema::from_iter(types))));
        Ok([reader.finish()?])
    }
}
