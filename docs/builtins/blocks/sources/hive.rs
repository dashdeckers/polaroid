//! `scan_parquet` and hive columns: which paths give them, how they are typed, what they replace.

use polars::prelude::*;
use serde_json::json;

use super::{framed, inside, scan_faults, scan_in, scanned};
use crate::core_tests::blocks::Scratch;
use crate::{Result, parquet, sorted};

#[test]
fn hive_columns_come_for_a_single_directory_alone_as_in_python() -> Result {
    let scratch = Scratch::new();
    for vehicle in ["A", "B"] {
        let name = format!("data/vehicle={vehicle}/p.parquet");
        parquet(&scratch, &name, df!("a" => [1i64])?)?;
    }
    let read = sorted(
        scanned("scan_parquet", json!({ "path": inside(&scratch, "data") }))?,
        "vehicle",
    )?;
    let vehicles: Vec<Option<&str>> = read
        .column("vehicle")?
        .str()?
        .iter()
        .collect();
    assert_eq!(vehicles, [Some("A"), Some("B")]);
    // a file or a glob reads the columns of its files alone
    for path in [
        "data/vehicle=A/p.parquet",
        "data/*/*.parquet",
        "data/**/*.parquet",
    ] {
        let read = scanned("scan_parquet", json!({ "path": inside(&scratch, path) }))?;
        assert_eq!(read.get_column_names(), ["a"], "{path}");
    }
    Ok(())
}

#[test]
fn hive_enabled_turns_hive_columns_off_for_a_directory_and_on_for_a_file_or_a_glob() -> Result {
    let scratch = Scratch::new();
    parquet(&scratch, "data/day=2/p.parquet", df!("a" => [1i64])?)?;
    let off = json!({ "path": inside(&scratch, "data"), "hive": { "enabled": false } });
    assert_eq!(scanned("scan_parquet", off)?.get_column_names(), ["a"]);
    for path in [
        "data/day=2/p.parquet",
        "data/*/*.parquet",
    ] {
        let on = json!({ "path": inside(&scratch, path), "hive": { "enabled": true } });
        assert_eq!(
            scanned("scan_parquet", on)?.get_column_names(),
            ["a", "day"],
            "{path}"
        );
    }
    Ok(())
}

#[test]
fn a_hive_value_is_a_number_a_date_or_a_text_and_hive_schema_types_it() -> Result {
    let scratch = Scratch::new();
    parquet(
        &scratch,
        "data/day=2024-01-02/p.parquet",
        df!("a" => [1i64])?,
    )?;
    parquet(&scratch, "whole/day=2/p.parquet", df!("a" => [1i64])?)?;
    let day = |args| -> Result<DataType> {
        Ok(scanned("scan_parquet", args)?
            .column("day")?
            .dtype()
            .clone())
    };
    let dates = inside(&scratch, "data");
    let whole = inside(&scratch, "whole");
    let schema = json!({ "fields": { "day": "Int32" }, "metadata": null });
    for (args, kind) in [
        (json!({ "path": dates }), DataType::Date),
        (
            json!({ "path": dates, "hive": { "try_parse_dates": false } }),
            DataType::String,
        ),
        (json!({ "path": whole }), DataType::Int64),
        (
            json!({ "path": whole, "hive": { "schema": schema } }),
            DataType::Int32,
        ),
    ] {
        assert_eq!(day(args.clone())?, kind, "{args}");
    }
    Ok(())
}

#[test]
fn files_at_other_depths_of_key_value_directories_are_a_fault_unless_hive_is_off() -> Result {
    let scratch = Scratch::new();
    parquet(&scratch, "rows/one.parquet", df!("a" => [1i64])?)?;
    parquet(&scratch, "rows/day=2/two.parquet", df!("a" => [2i64])?)?;
    let found =
        scan_faults("scan_parquet", json!({ "path": inside(&scratch, "rows") }))?.join("\n");
    assert!(
        found.starts_with("Columns scan: Polars cannot tell its columns")
            && found.contains("height of column 'day' (1) does not match DataFrame height (2)"),
        "{found}"
    );
    let off = json!({ "path": inside(&scratch, "rows"), "hive": { "enabled": false } });
    assert_eq!(scanned("scan_parquet", off)?.height(), 2);
    Ok(())
}

#[test]
fn a_hive_value_replaces_a_files_own_column_of_that_name() -> Result {
    let scratch = Scratch::new();
    parquet(
        &scratch,
        "rows/day=2/p.parquet",
        df!("a" => [1i64], "day" => [7i64])?,
    )?;
    for each_file in [false, true] {
        let args = json!({ "path": inside(&scratch, "rows"), "each_file": each_file });
        assert_eq!(
            scanned("scan_parquet", args)?,
            df!("a" => [1i64], "day" => [2i64])?
        );
    }
    Ok(())
}

#[test]
fn a_key_value_directory_above_the_pipelines_directory_replaces_a_column_where_the_whole_path_is_read()
-> Result {
    let scratch = Scratch::new();
    parquet(
        &scratch,
        "up=9/pipe/trips/day=2/one.parquet",
        df!("a" => [1i64], "up" => [1i64])?,
    )?;
    let directory = scratch
        .0
        .join("up=9/pipe");
    let on = json!({ "enabled": true });
    for (args, up) in [
        (json!({ "path": "trips" }), 1),
        (json!({ "path": "trips", "each_file": true }), 1),
        (json!({ "path": "trips/*/*.parquet", "each_file": true }), 1),
        (json!({ "path": "trips/*/*.parquet", "hive": on }), 9),
        (json!({ "path": "trips/day=2/one.parquet", "hive": on }), 9),
    ] {
        let read = framed(&scan_in("scan_parquet", args.clone(), &directory)?, "scan")?;
        let found = read.select(["up", "day"])?;
        assert_eq!(found, df!("up" => [up], "day" => [2i64])?, "{args}");
    }
    Ok(())
}
