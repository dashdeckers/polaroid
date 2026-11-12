//! Python's defaults of the options, and a table of them beside Rust's own for an upgrade.

use polaroid_builtins::{Filled, Python};
use polars::prelude::*;
use serde_json::{Value, json};

use super::Result;
use super::filled::filled;

/// Returns `given` read as `Filled<T>`, written as JSON.
fn written<T: Python>(given: Value) -> Result<Value> {
    let filled: Filled<T> = serde_json::from_value(given)?;
    Ok(serde_json::to_value(filled.0)?)
}

/// Returns true when `{}` reads as `T::python()`, compared as JSON.
fn empty_is_python<T: Python>() -> Result<bool> {
    Ok(written::<T>(json!({}))? == serde_json::to_value(T::python())?)
}

#[test]
fn nothing_given_is_pythons_default_for_every_options_type_used() -> Result {
    assert!(empty_is_python::<JoinArgs>()?);
    assert!(empty_is_python::<AsOfOptions>()?);
    assert!(empty_is_python::<UnionArgs>()?);
    assert!(empty_is_python::<HConcatOptions>()?);
    assert!(empty_is_python::<SortMultipleOptions>()?);
    assert!(empty_is_python::<DistinctOptionsDSL>()?);
    assert!(empty_is_python::<ParquetWriteOptions>()?);
    assert!(empty_is_python::<CsvWriterOptions>()?);
    Ok(())
}

#[test]
fn check_extension_of_csv_is_on_as_python_says() -> Result {
    let options: CsvWriterOptions = filled(json!({}))?;
    assert!(options.check_extension);
    Ok(())
}

#[test]
fn an_asof_join_given_in_part_is_filled_with_pythons_asof_defaults() -> Result {
    let forward = json!({ "how": { "AsOf": { "strategy": "Forward" } } });
    let args: JoinArgs = filled(forward)?;
    let python = AsOfOptions {
        strategy: AsofStrategy::Forward,
        ..AsOfOptions::python()
    };
    assert_eq!(args.how, JoinType::AsOf(Box::new(python)));
    Ok(())
}

#[test]
fn a_variant_given_over_its_default_replaces_only_the_fields_it_gives() -> Result {
    let args: JoinArgs = filled(json!({ "how": { "AsOf": { "allow_eq": false } } }))?;
    let JoinType::AsOf(options) = args.how else {
        return Err("no as-of join".into());
    };
    assert!(!options.allow_eq);
    assert!(options.check_sortedness);
    Ok(())
}

#[test]
fn every_default_the_handbook_promises_is_pythons_beside_rusts_own() -> Result {
    let asof = written::<JoinArgs>(json!({ "how": { "AsOf": {} } }))?;
    let csv = written::<CsvWriterOptions>(json!({}))?;
    let parquet = written::<ParquetWriteOptions>(json!({}))?;
    let polaroid = json!({
        "join": written::<JoinArgs>(json!({}))?,
        "asof": asof.pointer("/how/AsOf"),
        "concat": written::<UnionArgs>(json!({}))?,
        "concat_horizontal": written::<HConcatOptions>(json!({}))?,
        "sort": written::<SortMultipleOptions>(json!({}))?,
        "unique": written::<DistinctOptionsDSL>(json!({}))?,
        "csv": csv,
        "serialize": csv.pointer("/serialize_options"),
        "parquet": parquet,
        "statistics": parquet.pointer("/statistics"),
    });
    let rust = json!({
        "join": JoinArgs::default(),
        "asof": AsOfOptions::default(),
        "concat": UnionArgs::default(),
        "concat_horizontal": HConcatOptions::default(),
        "sort": SortMultipleOptions::default(),
        "unique": DistinctOptionsDSL::default(),
        "csv": CsvWriterOptions::default(),
        "serialize": SerializeOptions::default(),
        "parquet": ParquetWriteOptions::default(),
        "statistics": StatisticsOptions::default(),
    });
    // each field: Python's default, which polaroid's must be, then Rust's own
    let promised: Value = serde_json::from_str(
        r#"{
        "/join/how":                    ["Inner", "Inner"],
        "/join/validation":             ["ManyToMany", "ManyToMany"],
        "/join/nulls_equal":            [false, false],
        "/join/coalesce":               ["JoinSpecific", "JoinSpecific"],
        "/join/maintain_order":         ["None", "None"],
        "/join/build_side":             [null, null],
        "/asof/strategy":               ["Backward", "Backward"],
        "/asof/tolerance":              [null, null],
        "/asof/tolerance_str":          [null, null],
        "/asof/left_by":                [null, null],
        "/asof/right_by":               [null, null],
        "/asof/allow_eq":               [true, false],
        "/asof/check_sortedness":       [true, false],
        "/concat/diagonal":             [false, false],
        "/concat/to_supertypes":        [false, false],
        "/concat/parallel":             [true, true],
        "/concat/rechunk":              [false, false],
        "/concat/strict":               [false, false],
        "/concat/maintain_order":       [true, true],
        "/concat_horizontal/strict":    [false, false],
        "/concat_horizontal/parallel":  [true, true],
        "/sort/descending":             [[false], [false]],
        "/sort/nulls_last":             [[false], [false]],
        "/sort/maintain_order":         [false, false],
        "/sort/multithreaded":          [true, true],
        "/sort/limit":                  [null, null],
        "/unique/subset":               [null, null],
        "/unique/keep_strategy":        ["Any", "Any"],
        "/unique/maintain_order":       [false, false],
        "/csv/include_bom":             [false, false],
        "/csv/compression":             ["Uncompressed", "Uncompressed"],
        "/csv/check_extension":         [true, true],
        "/csv/include_header":          [true, true],
        "/csv/batch_size":              [1024, 1024],
        "/serialize/separator":         [44, 44],
        "/serialize/quote_char":        [34, 34],
        "/serialize/null":              ["", ""],
        "/serialize/line_terminator":   ["\n", "\n"],
        "/serialize/quote_style":       ["Necessary", "Necessary"],
        "/serialize/date_format":       [null, null],
        "/serialize/time_format":       [null, null],
        "/serialize/datetime_format":   [null, null],
        "/serialize/float_scientific":  [null, null],
        "/serialize/float_precision":   [null, null],
        "/serialize/decimal_comma":     [false, false],
        "/parquet/compression":         [{ "Zstd": null }, { "Zstd": null }],
        "/parquet/row_group_size":      [null, null],
        "/parquet/data_page_size":      [null, null],
        "/parquet/key_value_metadata":  [null, null],
        "/parquet/arrow_schema":        [null, null],
        "/statistics/min_value":        [true, true],
        "/statistics/max_value":        [true, true],
        "/statistics/distinct_count":   [false, false],
        "/statistics/null_count":       [true, true]
    }"#,
    )?;
    let moved: Vec<String> = promised
        .as_object()
        .into_iter()
        .flatten()
        .filter_map(|(at, defaults)| Some((at, defaults.get(0)?, defaults.get(1)?)))
        .flat_map(|(at, python, own)| {
            [
                (polaroid.pointer(at) != Some(python))
                    .then(|| format!("polaroid's `{at}` is no longer Python's {python}")),
                (rust.pointer(at) != Some(own))
                    .then(|| format!("Rust's `{at}` is no longer {own}: decide it again")),
            ]
        })
        .flatten()
        .collect();
    assert_eq!(moved, Vec::<String>::new());
    Ok(())
}
