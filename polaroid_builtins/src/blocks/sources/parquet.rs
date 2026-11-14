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
};
use polars_async::ASYNC;
use schemars::JsonSchema;
use serde::Deserialize;

use super::ScanPath;
use crate::Filled;

/// Scans Parquet files as one frame: a file, a directory of files, or a glob.
#[derive(Deserialize, JsonSchema)]
pub struct ScanParquet {
    /// The file, directory or glob it reads; a relative path starts at the pipeline's directory.
    pub path: ScanPath,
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
        let ScanPath { path, glob } = &self.path;
        let paths = [PlRefPath::try_from_path(
            path,
        )?];
        let files = ASYNC.block_in_place_on(expand_paths(&paths, *glob, &[], &mut None))?;
        if files.is_empty() {
            let why = format!("no file is found at `{}`", path.display());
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

    fn reads(&mut self) -> Vec<&mut PathBuf> {
        vec![&mut self.path.path]
    }

    fn plan(
        &self,
        _: [Input; 0],
    ) -> Result<[LazyFrame; 1], Refusal> {
        if self.each_file {
            return Ok([self.stacked()?]);
        }
        let ScanPath { path, glob } = &self.path;
        // Polars turns hive on for a directory only if no glob character is in its whole path
        let directory = !glob && path.is_dir();
        let hive = HiveOptions {
            enabled: self
                .hive
                .0
                .enabled
                .or(directory.then_some(true)),
            ..self.hive.0.clone()
        };
        let scan =
            LazyFrame::scan_parquet(PlRefPath::try_from_path(path)?, self.args(hive, *glob))?;
        Ok([scan])
    }
}
