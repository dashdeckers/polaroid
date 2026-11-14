//! `scan_parquet`: Parquet files read into a frame, the files' footers alone read at a check.

use std::path::Path;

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
