//! Blocks that write their frame into a file in a format Polars writes, and hand the frame on.

use std::ffi::OsStr;
use std::path::Path;
use std::sync::Arc;

use polaroid_core::{Block, Input, Refusal, Sink};
use polars::prelude::{
    CsvSerializer,
    CsvWriterOptions,
    DataFrame,
    FileWriteFormat,
    LazyFrame,
    ParquetWriteOptions,
    Schema,
    SchemaExt,
};
use schemars::JsonSchema;
use serde::Deserialize;

use crate::Filled;

/// Writes its frame into a CSV file, as Polars' `CsvWriterOptions` say.
#[derive(Deserialize, JsonSchema)]
pub struct WriteCsv {
    /// The file it writes, inside the output directory.
    pub path: String,
    /// Polars' options: header, separator and quote, compression, the formats of dates and floats.
    #[serde(default)]
    pub options: Filled<CsvWriterOptions>,
}

/// Writes its frame into a Parquet file, as Polars' `ParquetWriteOptions` say.
#[derive(Deserialize, JsonSchema)]
pub struct WriteParquet {
    /// The file it writes, inside the output directory.
    pub path: String,
    /// Polars' options: compression, statistics, the size of a row group, metadata.
    #[serde(default)]
    pub options: Filled<ParquetWriteOptions>,
}

impl Block for WriteCsv {
    const INPUTS: [&'static str; 1] = ["frame"];
    const OUTPUTS: [&'static str; 1] = ["frame"];

    /// Refuses a path whose extension does not fit the compression, as Polars' `check_extension`.
    fn valid(&self) -> Result<(), Refusal> {
        let options = &self.options.0;
        let found = Path::new(&self.path)
            .extension()
            .and_then(OsStr::to_str);
        let why = match options
            .compression
            .file_suffix()
        {
            _ if !options.check_extension => return Ok(()),
            Some(suffix) if found.is_some_and(|found| Some(found) != suffix.strip_prefix('.')) => {
                format!("the file is compressed, so its path ends in `{suffix}`")
            }
            None if matches!(found, Some("gz" | "zst" | "zstd")) => {
                "the file is not compressed, so its path ends in no `.gz`, `.zst`, `.zstd`"
                    .to_owned()
            }
            _ => return Ok(()),
        };
        Err(Refusal::at(
            "/path",
            format!("{why}, unless `check_extension` is off"),
        ))
    }

    /// Refuses a column Polars cannot write into CSV, tried on a null row, and hands the frame on.
    fn plan(
        &self,
        [input]: [Input; 1],
    ) -> Result<[LazyFrame; 1], Refusal> {
        let options = &self
            .options
            .0
            .serialize_options;
        for field in input
            .columns
            .iter_fields()
        {
            let column = Arc::new(Schema::from_iter([field.clone()]));
            CsvSerializer::new(column.clone(), options.clone())
                .and_then(|mut csv| {
                    csv.serialize_to_csv(&DataFrame::full_null(&column, 1), &mut Vec::new())
                })
                .map_err(|error| Refusal::of(format!("the column `{}`: {error}", field.name())))?;
        }
        Ok([input.frame])
    }
}

impl Sink for WriteCsv {
    fn target(&self) -> &Path {
        Path::new(&self.path)
    }

    fn format(&self) -> FileWriteFormat {
        FileWriteFormat::Csv(
            self.options
                .0
                .clone(),
        )
    }
}

impl Block for WriteParquet {
    const INPUTS: [&'static str; 1] = ["frame"];
    const OUTPUTS: [&'static str; 1] = ["frame"];

    fn plan(
        &self,
        [input]: [Input; 1],
    ) -> Result<[LazyFrame; 1], Refusal> {
        Ok([input.frame])
    }
}

impl Sink for WriteParquet {
    fn target(&self) -> &Path {
        Path::new(&self.path)
    }

    fn format(&self) -> FileWriteFormat {
        FileWriteFormat::Parquet(Arc::new(
            self.options
                .0
                .clone(),
        ))
    }
}
