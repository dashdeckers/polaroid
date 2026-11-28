//! `write_parquet`: Python's defaults and Polars' options, read back from the file.

use std::io::Cursor;

use polars::prelude::*;
use serde_json::json;

use super::{texts, written};
use crate::Result;

#[test]
fn write_parquet_writes_a_file_that_reads_back_the_same_with_zstd_and_statistics() -> Result {
    let (bytes, frame) = written(
        texts("write_parquet", json!({ "path": "cars.parquet" }))?,
        "cars.parquet",
    )?;
    let mut reader = ParquetReader::new(Cursor::new(bytes));
    let metadata = reader
        .get_metadata()?
        .clone();
    let column = metadata
        .row_groups
        .first()
        .and_then(|group| {
            group
                .parquet_columns()
                .first()
        })
        .ok_or("no column")?;
    assert_eq!(format!("{:?}", column.compression()), "Zstd");
    // the statistics min, max and nulls, and no count of distinct values
    let statistics = format!("{:?}", column.statistics(&metadata.footer_buf));
    for part in [
        "null_count: Some(0)",
        "distinct_count: None",
        "min_value: Some(1)",
        "max_value: Some(2)",
    ] {
        assert!(statistics.contains(part), "{statistics}");
    }
    assert_eq!(reader.finish()?, frame);
    Ok(())
}

#[test]
fn the_options_of_parquet_reach_the_file() -> Result {
    let options = json!({
        "row_group_size": 1,
        "compression": "Snappy",
        "key_value_metadata": { "Static": [["author", "polaroid"]] },
    });
    let args = json!({ "path": "cars.parquet", "options": options });
    let (bytes, _) = written(texts("write_parquet", args)?, "cars.parquet")?;
    let metadata = ParquetReader::new(Cursor::new(bytes))
        .get_metadata()?
        .clone();
    assert_eq!(
        metadata
            .row_groups
            .len(),
        2
    );
    let column = metadata
        .row_groups
        .first()
        .and_then(|group| {
            group
                .parquet_columns()
                .first()
        })
        .ok_or("no column")?;
    assert_eq!(format!("{:?}", column.compression()), "Snappy");
    let author = metadata
        .key_value_metadata
        .iter()
        .flatten()
        .find(|pair| pair.key == "author")
        .and_then(|pair| {
            pair.value
                .as_deref()
        });
    assert_eq!(author, Some("polaroid"));
    Ok(())
}
