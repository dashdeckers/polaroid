//! Blocks that write their frame into a file in a format Polars writes, and hand the frame on.

use std::ffi::OsStr;
use std::path::Path;
use std::sync::Arc;

use polaroid_core::{Block, Input, Refusal, Sink};
use polars::prelude::{
    CsvSerializer,
    CsvWriterOptions,
    DataFrame,
    ExternalCompression,
    FileWriteFormat,
    LazyFrame,
    ParquetCompression,
    ParquetWriteOptions,
    Schema,
    SchemaExt,
};
use schemars::JsonSchema;
use serde::Deserialize;

use crate::Filled;

/// The refusal of a gzip level above 9, which gzip crashes on in the middle of a run.
const GZIP: &str = "a level of gzip is a whole number from 0 to 9";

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

    /// Refuses a gzip level above 9, and a path that does not fit the compression, as Polars does.
    fn valid(&self) -> Result<(), Refusal> {
        let options = &self.options.0;
        if let ExternalCompression::Gzip { level: Some(level) } = options.compression
            && level > 9
        {
            return Err(Refusal::at("/options/compression/Gzip/level", GZIP));
        }
        if !options.check_extension {
            return Ok(());
        }
        let found = Path::new(&self.path)
            .extension()
            .and_then(OsStr::to_str);
        let why = match (options.compression, found) {
            (ExternalCompression::Gzip { .. }, Some(found)) if found != "gz" => {
                "a file compressed with gzip has a path that ends in `.gz`"
            }
            (ExternalCompression::Zstd { .. }, Some(found)) if found != "zst" => {
                "a file compressed with zstd has a path that ends in `.zst`"
            }
            (ExternalCompression::Uncompressed, Some("gz" | "zst" | "zstd")) => {
                "a file not compressed has a path that does not end in `.gz`, `.zst` or `.zstd`"
            }
            _ => return Ok(()),
        };
        Err(Refusal::at(
            "/path",
            format!("{why}, unless `check_extension` is off"),
        ))
    }

    /// Refuses a column Polars cannot write into CSV with the options, tried on a null row.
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
                .map_err(|error| {
                    let error = error.to_string();
                    let reason = error
                        .lines()
                        .next()
                        .unwrap_or_default();
                    let name = field.name();
                    Refusal::of(format!(
                        "Polars cannot write the column `{name}` into CSV: {reason}"
                    ))
                })?;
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

    /// Refuses a gzip level above 9, which Polars hands to gzip, and gzip crashes on.
    fn valid(&self) -> Result<(), Refusal> {
        match self
            .options
            .0
            .compression
        {
            ParquetCompression::Gzip(Some(level)) if level.compression_level() > 9 => {
                Err(Refusal::at("/options/compression/Gzip", GZIP))
            }
            _ => Ok(()),
        }
    }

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
