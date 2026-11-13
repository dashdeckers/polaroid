//! Blocks that read files on this machine into a frame, and read no row at a check.

use std::collections::BTreeMap;
use std::path::Path;
use std::sync::Arc;

use polaroid_core::{Block, Input, Pointer, Refusal};
use polars::io::path_utils::expand_paths;
use polars::prelude::{
    CsvParseOptions,
    DataType,
    Field,
    HiveOptions,
    LazyCsvReader,
    LazyFileListReader,
    LazyFrame,
    ParquetOptions,
    PlRefPath,
    PolarsResult,
    ScanArgsParquet,
    Schema,
    UnionArgs,
    concat,
};
use polars_async::ASYNC;
use schemars::JsonSchema;
use serde::Deserialize;

use crate::Filled;

/// Scans Parquet files as one frame: a file, a directory of files, or a glob.
#[derive(Deserialize, JsonSchema)]
pub struct ScanParquet {
    /// The file, directory or glob it reads; a relative path is taken from the working directory.
    pub path: String,
    /// Polars' options: a schema in place of the files' own, the parallel strategy, statistics.
    #[serde(default)]
    pub options: Filled<ParquetOptions>,
    /// Polars' hive options, for a column for each `key=value` directory.
    #[serde(default)]
    pub hive: Filled<HiveOptions>,
    /// Scans each file on its own and stacks the scans by name, casting to a type of both.
    #[serde(default)]
    pub each_file: bool,
}

/// Scans CSV files as one frame, every column text unless `schema_overrides` types it.
#[derive(Deserialize, JsonSchema)]
pub struct ScanCsv {
    /// The file or glob it reads; a relative path is taken from the working directory.
    pub path: String,
    /// Polars' options: the separator, quote, end of line and comment, nulls, the encoding.
    #[serde(default)]
    pub options: Filled<CsvParseOptions>,
    /// True if the first line names the columns, else they are `column_1`, `column_2` and so on.
    #[serde(default = "yes")]
    pub has_header: bool,
    /// The type of each column it names, which the reader parses the column's text as.
    #[serde(default)]
    pub schema_overrides: BTreeMap<String, DataType>,
}

/// The refusal of `try_parse_dates`, which says the way to dates.
const DATES: &str = "every column is text unless typed, so no date is found: give the column \
                     the type `Date` or `Datetime` in `schema_overrides`";

/// Returns true, which `has_header` is when left out, as in Python.
fn yes() -> bool {
    true
}

impl ScanParquet {
    /// Returns Polars' scan args of the options, with `hive` and `glob` as given.
    fn args(
        &self,
        hive_options: HiveOptions,
        glob: bool,
    ) -> ScanArgsParquet {
        let ParquetOptions {
            schema,
            parallel,
            low_memory,
            use_statistics,
        } = self
            .options
            .0
            .clone();
        ScanArgsParquet {
            schema,
            parallel,
            low_memory,
            use_statistics,
            hive_options,
            glob,
            ..ScanArgsParquet::default()
        }
    }

    /// Stacks a scan of each file that `path` lists, with hive on unless the node turns it off.
    fn stacked(&self) -> Result<LazyFrame, Refusal> {
        let hive = HiveOptions {
            enabled: Some(self.hive.0.enabled != Some(false)),
            ..self.hive.0.clone()
        };
        let path = [PlRefPath::new(&self.path)];
        let files = ASYNC.block_in_place_on(expand_paths(&path, true, &[], &mut None))?;
        if files.is_empty() {
            let why = format!("no file is found at `{}`", self.path);
            return Err(Refusal::at("/path", why));
        }
        let args = self.args(hive, false);
        let scans = files
            .iter()
            .map(|file| LazyFrame::scan_parquet(file.clone(), args.clone()))
            .collect::<PolarsResult<Vec<LazyFrame>>>()?;
        let union = UnionArgs {
            diagonal: true,
            to_supertypes: true,
            ..UnionArgs::default()
        };
        Ok(concat(scans, union)?)
    }
}

impl Block<0, 1> for ScanParquet {
    const INPUTS: [&'static str; 0] = [];
    const OUTPUTS: [&'static str; 1] = ["frame"];

    fn reads(&self) -> Vec<&Path> {
        vec![Path::new(&self.path)]
    }

    fn plan(
        &self,
        _: [Input; 0],
    ) -> Result<[LazyFrame; 1], Refusal> {
        if self.each_file {
            return Ok([self.stacked()?]);
        }
        let args = self.args(self.hive.0.clone(), true);
        let scan = LazyFrame::scan_parquet(PlRefPath::new(&self.path), args)?;
        Ok([scan])
    }
}

impl ScanCsv {
    /// Returns Polars' reader of the options, which takes every column as text from the header.
    fn reader(&self) -> LazyCsvReader {
        let options = &self.options.0;
        LazyCsvReader::new(PlRefPath::new(&self.path))
            .map_parse_options(|_| options.clone())
            .with_has_header(self.has_header)
            .with_infer_schema_length(Some(0))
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
            .reader()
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
                format!("the header has no column `{name}`"),
            )),
            None => Ok(()),
        }
    }
}

impl Block<0, 1> for ScanCsv {
    const INPUTS: [&'static str; 0] = [];
    const OUTPUTS: [&'static str; 1] = ["frame"];

    /// Refuses `try_parse_dates`, which finds no date when every column is read as text.
    fn valid(&self) -> Result<(), Refusal> {
        match self
            .options
            .0
            .try_parse_dates
        {
            true => Err(Refusal::at("/options/try_parse_dates", DATES)),
            false => Ok(()),
        }
    }

    fn reads(&self) -> Vec<&Path> {
        vec![Path::new(&self.path)]
    }

    fn plan(
        &self,
        _: [Input; 0],
    ) -> Result<[LazyFrame; 1], Refusal> {
        self.lacks()?;
        let types = self
            .schema_overrides
            .iter()
            .map(|(name, kind)| Field::new(name.into(), kind.clone()));
        let reader = self
            .reader()
            .with_dtype_overwrite(Some(Arc::new(Schema::from_iter(types))));
        Ok([reader.finish()?])
    }
}
