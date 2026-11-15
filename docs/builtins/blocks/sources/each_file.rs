//! `scan_parquet` with `each_file`: each file scanned on its own, and the scans stacked by name.

use std::fs;

use polars::prelude::*;
use serde_json::json;

use super::{inside, scan_faults, scanned};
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
fn each_file_casts_a_column_of_two_types_to_a_type_of_both_which_may_change_its_meaning() -> Result
{
    let scratch = Scratch::new();
    let day = df!("a" => [19724i32])?
        .lazy()
        .select([col("a").cast(DataType::Date)])
        .collect()?;
    let pairs = [
        (
            "numbers",
            df!("a" => [1i32])?,
            df!("a" => [2.5f64])?,
            DataType::Float64,
        ),
        (
            "mixed",
            df!("a" => [1i64])?,
            df!("a" => ["x"])?,
            DataType::String,
        ),
        ("dates", day.clone(), df!("a" => [5i64])?, DataType::Int64),
        (
            "flags",
            df!("a" => [true])?,
            df!("a" => [5i64])?,
            DataType::Int64,
        ),
        (
            "wide",
            df!("a" => [u64::MAX])?,
            df!("a" => [5i64])?,
            DataType::Float64,
        ),
        ("texts", day, df!("a" => ["x"])?, DataType::String),
    ];
    for (path, one, two, cast) in pairs {
        parquet(&scratch, &format!("{path}/one.parquet"), one)?;
        parquet(&scratch, &format!("{path}/two.parquet"), two)?;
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
    // a list and a number have no type of both
    let list = Column::new("a".into(), [Series::new("".into(), [1i64])]);
    parquet(
        &scratch,
        "lists/one.parquet",
        DataFrame::new_infer_height(vec![list])?,
    )?;
    parquet(&scratch, "lists/two.parquet", df!("a" => [5i64])?)?;
    let args = json!({ "path": inside(&scratch, "lists"), "each_file": true });
    let found = scan_faults("scan_parquet", args)?.join("\n");
    assert!(
        found.starts_with("Columns scan")
            && found.contains("failed to determine supertype of list[i64] and i64"),
        "{found}"
    );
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
    assert_eq!(scanned("scan_parquet", off)?.get_column_names(), ["a"]);
    Ok(())
}

#[test]
fn under_each_file_only_the_directories_below_path_give_columns() -> Result {
    let scratch = Scratch::new();
    parquet(
        &scratch,
        "year=2024/trips/day=2/one.parquet",
        df!("a" => [1i64])?,
    )?;
    for path in [
        "year=2024/trips",
        "year=2024/trips/*/*.parquet",
    ] {
        let path = inside(&scratch, path);
        let each = scanned("scan_parquet", json!({ "path": path, "each_file": true }))?;
        assert_eq!(each, df!("a" => [1i64], "day" => [2i64])?, "{path}");
    }
    let plain = scanned(
        "scan_parquet",
        json!({ "path": inside(&scratch, "year=2024/trips") }),
    )?;
    assert_eq!(plain.get_column_names(), ["a", "day"]);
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
            scan_faults("scan_parquet", json!({ "path": path, "each_file": true }))?,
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
