//! Python's defaults beside Rust's own in one table, which fails when an upgrade moves one.

use polaroid_builtins::{Explode, GroupByDynamic, Pivot, Rolling, ScanCsv, ScanParquet};
use polaroid_core::Block;
use polars::frame::PivotColumnNaming;
use polars::prelude::*;
use serde_json::{Value, json};

use super::Result;
use super::python::filled_as_json;

/// Returns a line for each row of `promised` that `polaroid` or `rust` breaks, or that is bad.
fn moved(
    promised: &Value,
    polaroid: &Value,
    rust: &Value,
) -> Vec<String> {
    let rows = promised
        .as_object()
        .into_iter()
        .flatten();
    rows.flat_map(|(at, defaults)| {
        match defaults
            .as_array()
            .map(Vec::as_slice)
        {
            Some([python, own]) => [
                (polaroid.pointer(at) != Some(python))
                    .then(|| format!("polaroid's `{at}` is no longer Python's {python}")),
                (rust.pointer(at) != Some(own))
                    .then(|| format!("Rust's `{at}` is no longer {own}: decide it again")),
            ],
            _ => [
                Some(format!("the row `{at}` needs Python's value and Rust's")),
                None,
            ],
        }
    })
    .flatten()
    .collect()
}

#[test]
fn every_default_the_handbook_promises_is_pythons_beside_rusts_own() -> Result {
    let asof = filled_as_json::<JoinArgs>(json!({ "how": { "AsOf": {} } }))?;
    let csv = filled_as_json::<CsvWriterOptions>(json!({}))?;
    let parquet = filled_as_json::<ParquetWriteOptions>(json!({}))?;
    let index = json!({ "Column": "t" });
    let rolling: Rolling =
        serde_json::from_value(json!({ "index_column": index, "period": "1i", "aggs": [] }))?;
    let dynamic: GroupByDynamic =
        serde_json::from_value(json!({ "index_column": index, "every": "1i", "aggs": [] }))?;
    let windows = DynamicGroupOptions::default();
    let pivot: Pivot =
        serde_json::from_value(json!({ "on": index, "on_columns": [], "index": [] }))?;
    let scan: ScanCsv = serde_json::from_value(json!({ "path": "rows.csv" }))?;
    let parquet_scan: ScanParquet = serde_json::from_value(json!({ "path": "rows.parquet" }))?;
    let [plan] = scan
        .plan([])
        .map_err(|refusal| refusal.why)?;
    let headers = match plan.logical_plan {
        DslPlan::Scan { scan_type, .. } => match *scan_type {
            FileScanDsl::Csv { options } => Some(options.infer_schema_files),
            _ => None,
        },
        _ => None,
    };
    let polaroid = json!({
        "join": filled_as_json::<JoinArgs>(json!({}))?,
        "asof": asof.pointer("/how/AsOf"),
        "concat": filled_as_json::<UnionArgs>(json!({}))?,
        "concat_horizontal": filled_as_json::<HConcatOptions>(json!({}))?,
        "sort": filled_as_json::<SortMultipleOptions>(json!({}))?,
        "unique": filled_as_json::<DistinctOptionsDSL>(json!({}))?,
        "csv": csv,
        "serialize": csv.pointer("/serialize_options"),
        "parquet": parquet,
        "statistics": parquet.pointer("/statistics"),
        "scan_parquet": filled_as_json::<ParquetOptions>(json!({}))?,
        "hive": filled_as_json::<HiveOptions>(json!({}))?,
        "scan_csv": filled_as_json::<CsvParseOptions>(json!({}))?,
        "csv_headers": { "infer_schema_files": headers },
        "glob": { "scan_parquet": parquet_scan.glob, "scan_csv": scan.glob },
        "explode": serde_json::from_value::<Explode>(json!({ "columns": [] }))?.options,
        "rolling": { "closed": rolling.closed },
        "pivot": {
            "maintain_order": pivot.maintain_order,
            "separator": pivot.separator,
            "column_naming": pivot.column_naming,
        },
        "group_by_dynamic": {
            "closed": dynamic.closed,
            "label": dynamic.label,
            "start_by": dynamic.start_by,
            "include_boundaries": dynamic.include_boundaries,
        },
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
        "scan_parquet": ParquetOptions::default(),
        "hive": HiveOptions::default(),
        "scan_csv": CsvParseOptions::default(),
        "csv_headers": { "infer_schema_files": CsvReadOptions::default().infer_schema_files },
        "glob": {
            "scan_parquet": ScanArgsParquet::default().glob,
            "scan_csv": LazyCsvReader::new(PlRefPath::new("rows.csv")).glob(),
        },
        // `ExplodeOptions` has no default in Rust
        "explode": { "empty_as_null": null, "keep_nulls": null },
        "rolling": { "closed": RollingGroupOptions::default().closed_window },
        // Rust's `pivot` takes plain arguments, with no default but the naming's
        "pivot": {
            "maintain_order": null,
            "separator": null,
            "column_naming": PivotColumnNaming::default(),
        },
        "group_by_dynamic": {
            "closed": windows.closed_window,
            "label": windows.label,
            "start_by": windows.start_by,
            "include_boundaries": windows.include_boundaries,
        },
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
        "/parquet/compat_level":        [null, null],
        "/statistics/min_value":        [true, true],
        "/statistics/max_value":        [true, true],
        "/statistics/distinct_count":   [false, false],
        "/statistics/null_count":       [true, true],
        "/statistics/binary_statistics_truncate_length": [null, null],
        "/scan_parquet/schema":         [null, null],
        "/scan_parquet/parallel":       ["Auto", "Auto"],
        "/scan_parquet/low_memory":     [false, false],
        "/scan_parquet/use_statistics": [true, true],
        "/hive/enabled":                [null, true],
        "/hive/hive_start_idx":         [0, 0],
        "/hive/schema":                 [null, null],
        "/hive/try_parse_dates":        [true, true],
        "/scan_csv/separator":          [44, 44],
        "/scan_csv/quote_char":         [34, 34],
        "/scan_csv/eol_char":           [10, 10],
        "/scan_csv/encoding":           ["Utf8", "Utf8"],
        "/scan_csv/null_values":        [null, null],
        "/scan_csv/missing_is_null":    [true, true],
        "/scan_csv/truncate_ragged_lines": [false, false],
        "/scan_csv/comment_prefix":     [null, null],
        "/scan_csv/try_parse_dates":    [false, false],
        "/scan_csv/decimal_comma":      [false, false],
        "/csv_headers/infer_schema_files": [18446744073709551615, 10],
        "/glob/scan_parquet":           [true, true],
        "/glob/scan_csv":               [true, true],
        "/explode/empty_as_null":       [true, null],
        "/explode/keep_nulls":          [true, null],
        "/rolling/closed":              ["Right", "Left"],
        "/pivot/maintain_order":        [false, null],
        "/pivot/separator":             ["_", null],
        "/pivot/column_naming":         ["Auto", "Auto"],
        "/group_by_dynamic/closed":     ["Left", "Left"],
        "/group_by_dynamic/label":      ["Left", "Left"],
        "/group_by_dynamic/start_by":   ["WindowBound", "WindowBound"],
        "/group_by_dynamic/include_boundaries": [false, false]
    }"#,
    )?;
    assert_eq!(moved(&promised, &polaroid, &rust), Vec::<String>::new());
    Ok(())
}

#[test]
fn a_row_of_the_table_without_two_values_is_refused() {
    let promised = json!({ "/how": ["Inner"], "/validation": ["ManyToMany", "ManyToMany", "x"] });
    let options = json!({ "how": "Inner", "validation": "ManyToMany" });
    let refused = [
        "the row `/how` needs Python's value and Rust's",
        "the row `/validation` needs Python's value and Rust's",
    ];
    assert_eq!(moved(&promised, &options, &options), refused);
}
