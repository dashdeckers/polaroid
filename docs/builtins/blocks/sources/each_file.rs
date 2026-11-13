//! `scan_parquet` with `each_file`: each file scanned on its own, and the scans stacked by name.

use std::fs;

use polars::prelude::*;
use serde_json::json;

use super::{faults, inside, names, scanned};
use crate::core_tests::blocks::Scratch;
use crate::{Result, numbers, numbers_or_nulls, parquet, sorted};

#[test]
fn each_file_stacks_files_by_name_with_nulls_where_a_file_lacks_a_column() -> Result {
    let scratch = Scratch::new();
    parquet(&scratch, "rows/one.parquet", df!("a" => [1i64, 2])?)?;
    parquet(
        &scratch,
        "rows/two.parquet",
        df!("a" => [3i64], "b" => ["x"])?,
    )?;
    let read = scanned(
        "scan_parquet",
        json!({ "path": inside(&scratch, "rows"), "each_file": true }),
    )?;
    assert_eq!(numbers(&read, "a")?, [1, 2, 3]);
    let b: Vec<Option<&str>> = read
        .column("b")?
        .str()?
        .iter()
        .collect();
    assert_eq!(b, [None, None, Some("x")]);
    Ok(())
}

#[test]
fn each_file_casts_a_column_of_two_types_to_a_type_of_both() -> Result {
    let scratch = Scratch::new();
    parquet(&scratch, "numbers/one.parquet", df!("a" => [1i32])?)?;
    parquet(&scratch, "numbers/two.parquet", df!("a" => [2.5f64])?)?;
    parquet(&scratch, "mixed/one.parquet", df!("a" => [1i64])?)?;
    parquet(&scratch, "mixed/two.parquet", df!("a" => ["x"])?)?;
    for (path, cast) in [
        ("numbers", DataType::Float64),
        ("mixed", DataType::String),
    ] {
        let read = scanned(
            "scan_parquet",
            json!({ "path": inside(&scratch, path), "each_file": true }),
        )?;
        assert_eq!(
            read.column("a")?
                .dtype(),
            &cast,
            "{path}"
        );
    }
    Ok(())
}

#[test]
fn each_file_reads_nested_directories_and_a_column_for_each_key_value_one() -> Result {
    let scratch = Scratch::new();
    parquet(&scratch, "rows/one.parquet", df!("a" => [1i64])?)?;
    parquet(&scratch, "rows/day=2/two.parquet", df!("a" => [2i64])?)?;
    parquet(
        &scratch,
        "rows/day=2/deep/three.parquet",
        df!("a" => [3i64])?,
    )?;
    let args = json!({ "path": inside(&scratch, "rows"), "each_file": true });
    let read = sorted(scanned("scan_parquet", args)?, "a")?;
    assert_eq!(numbers(&read, "a")?, [1, 2, 3]);
    assert_eq!(numbers_or_nulls(&read, "day")?, [None, Some(2), Some(2)]);
    // hive is on under each_file unless the node turns it off
    let hive = json!({ "enabled": false });
    let off = json!({ "path": inside(&scratch, "rows"), "each_file": true, "hive": hive });
    assert_eq!(names(&scanned("scan_parquet", off)?), ["a"]);
    Ok(())
}

#[test]
fn under_each_file_a_key_value_directory_above_path_gives_a_column_too() -> Result {
    let scratch = Scratch::new();
    parquet(
        &scratch,
        "year=2024/trips/day=2/one.parquet",
        df!("a" => [1i64])?,
    )?;
    let path = inside(&scratch, "year=2024/trips");
    let each = scanned("scan_parquet", json!({ "path": path, "each_file": true }))?;
    assert_eq!(names(&each), ["a", "year", "day"]);
    assert_eq!(
        names(&scanned("scan_parquet", json!({ "path": path }))?),
        ["a", "day"]
    );
    Ok(())
}

#[test]
fn each_file_over_a_directory_or_a_glob_of_no_files_is_refused_at_path() -> Result {
    let scratch = Scratch::new();
    fs::create_dir_all(
        scratch
            .0
            .join("empty"),
    )?;
    for path in [
        inside(&scratch, "empty"),
        inside(&scratch, "empty/*.parquet"),
    ] {
        let refused = format!("Plan scan, at /path: no file is found at `{path}`");
        assert_eq!(
            faults("scan_parquet", json!({ "path": path, "each_file": true }))?,
            [refused]
        );
    }
    Ok(())
}

#[test]
fn a_bracket_in_a_name_is_a_glob_in_path_but_not_in_a_file_that_each_file_lists() -> Result {
    let scratch = Scratch::new();
    parquet(&scratch, "odd/a[1].parquet", df!("a" => [1i64])?)?;
    let each = json!({ "path": inside(&scratch, "odd"), "each_file": true });
    assert_eq!(numbers(&scanned("scan_parquet", each)?, "a")?, [1]);
    // `[[]` is the glob of a `[` itself
    let escaped = json!({ "path": inside(&scratch, "odd/a[[]1].parquet") });
    assert_eq!(numbers(&scanned("scan_parquet", escaped)?, "a")?, [1]);
    Ok(())
}
