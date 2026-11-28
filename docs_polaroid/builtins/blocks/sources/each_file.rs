//! `scan_parquet` with `each_file`: each file scanned on its own, and the scans stacked by name.

use std::fs;

use polars::prelude::*;
use serde_json::{Value, json};

use super::{framed, inside, scan_faults, scan_in, scanned};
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
    let hive = json!({ "enabled": false });
    let off = json!({ "path": inside(&scratch, "rows"), "each_file": true, "hive": hive });
    assert_eq!(scanned("scan_parquet", off)?.get_column_names(), ["a"]);
    Ok(())
}

#[test]
fn under_each_file_hive_columns_come_from_the_path_as_written_and_below() -> Result {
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
        let args = json!({ "path": path, "each_file": true });
        let each = framed(&scan_in("scan_parquet", args, &scratch.0)?, "scan")?;
        let found = df!("a" => [1i64], "year" => [2024i64], "day" => [2i64])?;
        assert_eq!(each, found, "{path}");
    }
    let plain = framed(
        &scan_in(
            "scan_parquet",
            json!({ "path": "year=2024/trips" }),
            &scratch.0,
        )?,
        "scan",
    )?;
    assert_eq!(plain.get_column_names(), ["a", "day"]);
    Ok(())
}

/// Writes a file of `a` 0, 1 and so on into `name/k=<value>` for each value, inside `scratch`.
fn keyed(
    scratch: &Scratch,
    name: &str,
    values: &[&str],
) -> Result {
    for (a, value) in (0i64..).zip(values) {
        parquet(
            scratch,
            &format!("{name}/k={value}/f.parquet"),
            df!("a" => [a])?,
        )?;
    }
    Ok(())
}

/// Returns the rows of `scan_parquet` with `args` in the pipeline's directory `scratch`, by `a`.
fn keyed_rows(
    scratch: &Scratch,
    args: Value,
) -> Result<DataFrame> {
    sorted(
        framed(&scan_in("scan_parquet", args, &scratch.0)?, "scan")?,
        "a",
    )
}

#[test]
fn under_each_file_hive_values_of_one_kind_read_as_a_scan_of_their_directory_reads_them() -> Result
{
    let scratch = Scratch::new();
    for (name, values) in [
        ("numbers", ["1", "20"]),
        ("dates", ["2024-01-01", "2024-01-02"]),
        ("texts", ["a", "b c"]),
    ] {
        keyed(&scratch, name, &values)?;
        let each = keyed_rows(&scratch, json!({ "path": name, "each_file": true }))?;
        assert_eq!(
            each,
            keyed_rows(&scratch, json!({ "path": name }))?,
            "{name}"
        );
    }
    Ok(())
}

#[test]
fn under_each_file_hive_values_of_two_kinds_are_typed_per_file_and_widened_as_concat_widens()
-> Result {
    let scratch = Scratch::new();
    let nulls = "__HIVE_DEFAULT_PARTITION__";
    for (name, values, k) in [
        (
            "dates",
            ["2024-01-01", "5"],
            Column::new("k".into(), [19723i64, 5]),
        ),
        ("flags", ["true", "1"], Column::new("k".into(), [1i64, 1])),
        ("zeros", ["01", "x"], Column::new("k".into(), ["1", "x"])),
        (
            "nulls",
            [nulls, "1"],
            Column::new("k".into(), [None, Some("1")]),
        ),
        ("empty", ["", "1"], Column::new("k".into(), ["", "1"])),
    ] {
        keyed(&scratch, name, &values)?;
        let each = keyed_rows(&scratch, json!({ "path": name, "each_file": true }))?;
        assert_eq!(each.column("k")?, &k, "{name}");
    }
    Ok(())
}

#[test]
fn under_each_file_hive_schema_gives_values_of_two_kinds_one_type_or_stops_where_one_does_not_fit()
-> Result {
    let scratch = Scratch::new();
    keyed(&scratch, "dates", &["2024-01-01", "5"])?;
    let text = json!({ "fields": { "k": "String" }, "metadata": null });
    let args = json!({ "path": "dates", "each_file": true, "hive": { "schema": text } });
    let k = Column::new("k".into(), ["2024-01-01", "5"]);
    assert_eq!(keyed_rows(&scratch, args)?.column("k")?, &k);
    let number = json!({ "fields": { "k": "Int64" }, "metadata": null });
    let args = json!({ "path": "dates", "each_file": true, "hive": { "schema": number } });
    let said = format!("{:?}", keyed_rows(&scratch, args).err());
    assert!(
        said.contains("invalid primitive value found during CSV parsing"),
        "{said}"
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
    let escaped = json!({ "path": inside(&scratch, "odd/a[[]1].parquet") });
    assert_eq!(numbers(&scanned("scan_parquet", escaped)?, "a")?, [1]);
    Ok(())
}
