//! `scan_parquet`: Parquet files read into a frame, the files' footers alone read at a check.

use std::path::PathBuf;

use polaroid_core::{Block, Input, Refusal};
use polars::io::path_utils::expand_paths;
use polars::prelude::{
    HiveOptions,
    LazyFrame,
    ParquetOptions,
    PlRefPath,
    PolarsResult,
    ScanArgsParquet,
    UnionArgs,
    concat,
    lit,
};
use polars_async::ASYNC;
use polars_plan::plans::hive::hive_partitions_from_paths;
use schemars::JsonSchema;
use serde::Deserialize;

use super::{ScanPath, yes};
use crate::Filled;

/// Scans Parquet files as one frame: a file, a directory of files, or a glob.
#[derive(Deserialize, JsonSchema)]
pub struct ScanParquet {
    /// The file, directory or glob it reads; a relative path starts at the pipeline's directory.
    pub path: ScanPath,
    /// Reads `path` as a glob if it has a `*`, a `?` or a `[`; off, it reads it as plain text.
    #[serde(default = "yes")]
    pub glob: bool,
    /// Polars' options: a schema in place of the files' own, the parallel strategy, statistics.
    #[serde(default)]
    pub options: Filled<ParquetOptions>,
    /// Polars' hive options, for a column for each `key=value` directory; on for a plain directory.
    #[serde(default)]
    pub hive: Filled<HiveOptions>,
    /// Scans each file on its own and stacks the scans by column name, casting each column to a
    /// type that fits it in every file.
    #[serde(default)]
    pub each_file: bool,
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

    /// Stacks a scan of each file that `path` lists, with the hive columns of its path as written.
    fn stacked(&self) -> Result<LazyFrame, Refusal> {
        let path = &self.path.path;
        let paths = [PlRefPath::try_from_path(
            path,
        )?];
        let glob = self
            .path
            .glob(self.glob);
        let files = ASYNC.block_in_place_on(expand_paths(&paths, glob, &[], &mut None))?;
        if files.is_empty() {
            let why = format!("no file is found at `{}`", path.display());
            return Err(Refusal::at("/path", why));
        }
        let args = self.args(HiveOptions::new_disabled(), false);
        let scans = files
            .iter()
            .map(|file| self.hived(LazyFrame::scan_parquet(file.clone(), args.clone())?, file))
            .collect::<PolarsResult<Vec<LazyFrame>>>()?;
        let union = UnionArgs {
            diagonal: true,
            to_supertypes: true,
            ..UnionArgs::default()
        };
        Ok(concat(scans, union)?)
    }

    /// Adds to `scan` the hive columns of `file`'s path as written, typed by Polars' hive parser.
    fn hived(
        &self,
        mut scan: LazyFrame,
        file: &PlRefPath,
    ) -> PolarsResult<LazyFrame> {
        let hive = &self.hive.0;
        let written = self
            .path
            .written(file.as_std_path());
        if hive.enabled == Some(false)
            || !written
                .to_string_lossy()
                .contains('=')
        {
            return Ok(scan);
        }
        let columns = scan.collect_schema()?;
        let written = [PlRefPath::try_from_path(
            &written,
        )?];
        let schema = hive.schema.clone();
        let found =
            hive_partitions_from_paths(&written, 0, schema, &columns, hive.try_parse_dates)?;
        let values = found
            .iter()
            .flat_map(|found| found.df().columns())
            .map(|column| {
                lit(column
                    .as_materialized_series()
                    .clone())
                .first()
            });
        Ok(scan.with_columns(values.collect::<Vec<_>>()))
    }
}

impl Block<0, 1> for ScanParquet {
    const INPUTS: [&'static str; 0] = [];
    const OUTPUTS: [&'static str; 1] = ["frame"];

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
        if self.each_file {
            return Ok([self.stacked()?]);
        }
        let glob = self
            .path
            .glob(self.glob);
        let path = &self.path.path;
        let hive = HiveOptions {
            enabled: self
                .hive
                .0
                .enabled
                .or(Some(!glob && path.is_dir())),
            ..self.hive.0.clone()
        };
        let scan = LazyFrame::scan_parquet(PlRefPath::try_from_path(path)?, self.args(hive, glob))?;
        Ok([scan])
    }
}
