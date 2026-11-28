//! `write_csv`: Python's defaults, characters, compression, and what Polars cannot write.

use std::io::Cursor;

use polaroid_builtins::{WriteCsv, WriteParquet};
use polaroid_core::{Fault, Refusal, Stage};
use polars::prelude::*;
use serde_json::{Value, json};

use super::{texts, writing, written};
use crate::{Result, checked, numbers, refused};

#[test]
fn write_csv_writes_its_frame_with_pythons_defaults_and_hands_the_frame_on() -> Result {
    let (bytes, frame) = written(
        texts("write_csv", json!({ "path": "cars.csv" }))?,
        "cars.csv",
    )?;
    assert_eq!(String::from_utf8(bytes)?, "n,s\n1,a;b\n2,a;b\n");
    assert_eq!(numbers(&frame, "n")?, [1, 2]);
    Ok(())
}

#[test]
fn a_separator_and_a_quote_are_written_as_characters_as_in_python() -> Result {
    let characters = json!({ "separator": ";", "quote_char": "'" });
    let args = json!({ "path": "cars.csv", "options": { "serialize_options": characters } });
    let (bytes, _) = written(texts("write_csv", args)?, "cars.csv")?;
    assert_eq!(String::from_utf8(bytes)?, "n;s\n1;'a;b'\n2;'a;b'\n");
    Ok(())
}

#[test]
fn check_extension_refuses_a_path_that_does_not_fit_the_compression_unless_it_is_off() -> Result {
    let gzip = json!({ "Gzip": { "level": null } });
    let why = |path: &str, options: Value| {
        refused::<WriteCsv>(json!({ "path": path, "options": options }))
            .map(|refusal| refusal.map(|refusal| refusal.why))
    };
    let compressed = "a file compressed with gzip has a path that ends in `.gz`, unless `check_extension` is off";
    let plain = "a file not compressed has a path that does not end in `.gz`, `.zst` or `.zstd`, \
                 unless `check_extension` is off";
    assert_eq!(
        why("cars.csv", json!({ "compression": gzip }))?.as_deref(),
        Some(compressed)
    );
    assert_eq!(why("cars.gz", json!({}))?.as_deref(), Some(plain));
    // a path that fits, or has no extension at all, passes, as in Polars
    assert_eq!(why("cars.csv.gz", json!({ "compression": gzip }))?, None);
    assert_eq!(why("cars", json!({ "compression": gzip }))?, None);
    let off = json!({ "compression": gzip, "check_extension": false });
    assert_eq!(why("cars.csv", off)?, None);
    Ok(())
}

#[test]
fn a_csv_file_compressed_with_gzip_or_zstd_reads_back_as_the_plain_file_does() -> Result {
    let read = |path: &str, compression: Value| {
        let args = json!({ "path": path, "options": { "compression": compression } });
        let (bytes, _) = written(texts("write_csv", args)?, path)?;
        Result::Ok(CsvReader::new(Cursor::new(bytes)).finish()?)
    };
    let plain = read("cars.csv", json!("Uncompressed"))?;
    let gzip = read("cars.csv.gz", json!({ "Gzip": { "level": 9 } }))?;
    let zstd = read("cars.csv.zst", json!({ "Zstd": { "level": null } }))?;
    assert_eq!((&gzip, &zstd), (&plain, &plain));
    Ok(())
}

#[test]
fn a_gzip_level_above_9_is_refused_at_the_check_by_both_sinks() -> Result {
    let why = "a level of gzip is a whole number from 0 to 9";
    let csv =
        json!({ "path": "cars.csv.gz", "options": { "compression": { "Gzip": { "level": 10 } } } });
    assert_eq!(
        refused::<WriteCsv>(csv)?,
        Some(Refusal::at("/options/compression/Gzip/level", why))
    );
    let parquet = json!({ "path": "cars.parquet", "options": { "compression": { "Gzip": 10 } } });
    assert_eq!(
        refused::<WriteParquet>(parquet)?,
        Some(Refusal::at("/options/compression/Gzip", why))
    );
    let nine = json!({ "path": "cars.parquet", "options": { "compression": { "Gzip": 9 } } });
    assert_eq!(refused::<WriteParquet>(nine)?, None);
    Ok(())
}

/// Returns the faults of a `write_csv` node with `options` over the column that `column` makes.
fn faults(
    column: Expr,
    options: Value,
) -> Result<Vec<Fault>> {
    let args = json!({ "path": "cars.csv", "options": options });
    let nodes = writing("select", column, "write_csv", args)?;
    Ok(checked(nodes)?
        .faults()
        .cloned()
        .collect())
}

/// Returns the fault of the node `write` at stage `Plan`, for `why`.
fn planned(why: &str) -> Fault {
    Fault {
        node: Some("write".into()),
        ..Fault::new(Stage::Plan, why)
    }
}

#[test]
fn a_column_that_polars_cannot_write_into_csv_is_refused_at_the_check_with_its_name() -> Result {
    let list = col("n").implode(true);
    let nested =
        "Polars cannot write the column `n` into CSV: CSV format does not support nested data";
    assert_eq!(faults(list, json!({}))?, [planned(nested)]);
    // a binary column too, with the first line of Polars' reason
    let bytes = col("n")
        .cast(DataType::String)
        .cast(DataType::Binary);
    let binary =
        "Polars cannot write the column `n` into CSV: datatype binary cannot be written to CSV";
    assert_eq!(faults(bytes, json!({}))?, [planned(binary)]);
    Ok(())
}

#[test]
fn a_date_format_that_polars_cannot_use_is_refused_at_the_check_by_the_same_trial() -> Result {
    let date = col("n").cast(DataType::Date);
    let format = json!({ "serialize_options": { "date_format": "%Q" } });
    let why =
        "Polars cannot write the column `n` into CSV: cannot format NaiveDate with format '%Q'";
    assert_eq!(faults(date, format)?, [planned(why)]);
    Ok(())
}
