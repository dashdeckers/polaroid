//! The blocks that write a file: CSV and Parquet, checked and run into an output directory.

use std::fs;
use std::io::Cursor;

use polaroid_builtins::WriteCsv;
use polaroid_core::{Fault, FrameId, Stage};
use polaroid_run::{Mode, Output, run};
use polars::prelude::*;
use serde_json::{Value, json};

use crate::core_tests::blocks::Scratch;
use crate::{Result, checked, node, numbers, refused};

/// Returns the rows `n` 1 and 2, a node `more` of `block` over them, and a node `write` of `sink`.
fn writing(
    block: &str,
    exprs: Expr,
    sink: &str,
    args: Value,
) -> Result<Value> {
    let exprs = serde_json::to_value([exprs])?;
    Ok(json!([
        node(
            "rows",
            "rows",
            json!([]),
            json!({ "columns": { "n": [1, 2] } })
        ),
        node(
            "more",
            block,
            json!(["rows/frame"]),
            json!({ "exprs": exprs })
        ),
        node("write", sink, json!(["more/frame"]), args),
    ]))
}

/// Returns the rows `n` 1 and 2 with a text `s` beside them, and a node `write` of `sink`.
fn texts(
    sink: &str,
    args: Value,
) -> Result<Value> {
    writing("with_columns", lit("a;b").alias("s"), sink, args)
}

/// Runs `nodes` into a new output directory, and returns the bytes of `path` and `write`'s frame.
fn written(
    nodes: Value,
    path: &str,
) -> Result<(Vec<u8>, DataFrame)> {
    let scratch = Scratch::new();
    let pipeline = scratch
        .0
        .join("plant.json");
    fs::write(&pipeline, "{}")?;
    let output = Output::open(
        &scratch
            .0
            .join("out"),
        &pipeline,
    )?;
    let frame = FrameId::try_from("write/frame".to_owned())?;
    let mut frames = run(
        &checked(nodes)?,
        &[frame],
        &["write".into()],
        &output,
        Mode::Swap,
    )?;
    let bytes = fs::read(
        output
            .directory()
            .join(path),
    )?;
    Ok((
        bytes,
        frames
            .pop()
            .ok_or("no frame")?,
    ))
}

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
    let compressed =
        "the file is compressed, so its path ends in `.gz`, unless `check_extension` is off";
    let plain = "the file is not compressed, so its path ends in no `.gz`, `.zst`, `.zstd`, \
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
fn a_csv_file_compressed_with_gzip_starts_with_the_bytes_of_gzip() -> Result {
    let gzip = json!({ "compression": { "Gzip": { "level": null } } });
    let args = json!({ "path": "cars.csv.gz", "options": gzip });
    let (bytes, _) = written(texts("write_csv", args)?, "cars.csv.gz")?;
    assert_eq!(bytes.get(..2), Some([0x1f, 0x8b].as_slice()));
    Ok(())
}

#[test]
fn a_column_that_polars_cannot_write_into_csv_is_refused_at_the_check_with_its_name() -> Result {
    let refused = |column: Expr| {
        let nodes = writing("select", column, "write_csv", json!({ "path": "cars.csv" }))?;
        let faults: Vec<Fault> = checked(nodes)?
            .faults()
            .cloned()
            .collect();
        Result::Ok(faults)
    };
    let fault = |why: &str| Fault {
        node: Some("write".into()),
        ..Fault::new(Stage::Plan, why)
    };
    let list = col("n").implode(true);
    let nested = "the column `n`: CSV format does not support nested data";
    assert_eq!(refused(list)?, [fault(nested)]);
    let bytes = col("n")
        .cast(DataType::String)
        .cast(DataType::Binary);
    let binary = "the column `n`: datatype binary cannot be written to CSV\n\n\
                  Consider using JSON or a binary format.";
    assert_eq!(refused(bytes)?, [fault(binary)]);
    Ok(())
}

#[test]
fn write_parquet_writes_a_file_that_reads_back_the_same() -> Result {
    let (bytes, frame) = written(
        texts("write_parquet", json!({ "path": "cars.parquet" }))?,
        "cars.parquet",
    )?;
    let read = ParquetReader::new(Cursor::new(bytes)).finish()?;
    assert_eq!(read, frame);
    Ok(())
}

#[test]
fn the_options_of_parquet_reach_the_file() -> Result {
    let args = json!({ "path": "cars.parquet", "options": { "row_group_size": 1 } });
    let (bytes, _) = written(texts("write_parquet", args)?, "cars.parquet")?;
    let mut reader = ParquetReader::new(Cursor::new(bytes));
    assert_eq!(
        reader
            .get_metadata()?
            .row_groups
            .len(),
        2
    );
    Ok(())
}
