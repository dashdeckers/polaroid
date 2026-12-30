//! `read_excel`: names from the header row alone, every column text unless typed, cells as values.

mod apart;
mod cells;

use polaroid_core::{FrameId, Pipeline};
use polars::prelude::*;
use serde_json::{Value, json};

use super::{framed, inside, scan, scan_faults};
use crate::core_tests::blocks::Scratch;
use crate::pipelines::checked;
use crate::workbooks::workbook;
use crate::{Result, node};

/// Writes `book.xlsx` of `sheets` inside `scratch`, and returns its path as a node writes it.
fn book(
    scratch: &Scratch,
    sheets: &[(&str, Value)],
) -> Result<String> {
    workbook(scratch, "book.xlsx", sheets)?;
    Ok(inside(scratch, "book.xlsx"))
}

/// Returns the names and types of the columns that the check of `pipeline` found for `scan`.
fn columns(pipeline: &Pipeline) -> Result<Vec<(String, DataType)>> {
    Ok(pipeline
        .columns(&FrameId::new("scan".into(), "frame"))?
        .iter()
        .map(|(name, dtype)| (name.to_string(), dtype.clone()))
        .collect())
}

/// Returns the column `name` of `rows` as texts, `None` where one is null.
fn texts(
    rows: &DataFrame,
    name: &str,
) -> Result<Vec<Option<String>>> {
    Ok(rows
        .column(name)?
        .str()?
        .iter()
        .map(|text| text.map(str::to_owned))
        .collect())
}

/// Returns the pairs of a name and the type `String`, as the check finds an untyped sheet.
fn text(names: &[&str]) -> Vec<(String, DataType)> {
    names
        .iter()
        .map(|name| (name.to_string(), DataType::String))
        .collect()
}

#[test]
fn a_sheet_is_read_with_its_names_from_the_first_row_that_holds_a_value_every_column_as_text()
-> Result {
    let scratch = Scratch::new();
    let rows = json!([
        [],
        [null, "name", "n"],
        ["x", "a", 3],
        [null, "b", 4],
        [],
        [null, true]
    ]);
    let path = book(&scratch, &[("cars", rows)])?;
    let pipeline = scan("read_excel", json!({ "path": path }))?;
    assert_eq!(columns(&pipeline)?, text(&["name", "n"]));
    let read = framed(&pipeline, "scan")?;
    assert_eq!(
        texts(&read, "name")?,
        [
            Some("a".into()),
            Some("b".into()),
            None,
            Some("true".into())
        ]
    );
    assert_eq!(
        texts(&read, "n")?,
        [
            Some("3".into()),
            Some("4".into()),
            None,
            None
        ]
    );
    Ok(())
}

#[test]
fn an_error_cell_in_a_typed_column_fails_the_run_with_its_text_also_when_a_select_drops_it()
-> Result {
    let scratch = Scratch::new();
    let rows = json!([["n", "m"], [1, "a"], [{ "error": "#DIV/0!" }, "b"]]);
    let path = book(&scratch, &[("cars", rows)])?;
    let args = json!({ "path": path, "schema_overrides": { "n": "Int64" } });
    let m = json!({ "exprs": [{ "Column": "m" }] });
    let pipeline = checked(json!([
        node("scan", "read_excel", json!([]), args),
        node("m", "select", json!(["scan/frame"]), m),
    ]))?;
    assert_eq!(
        columns(&pipeline)?,
        [
            ("n".to_owned(), DataType::Int64),
            ("m".to_owned(), DataType::String)
        ]
    );
    for frame in ["scan", "m"] {
        let failed = framed(&pipeline, frame).map_err(|error| error.to_string());
        assert!(failed.is_err_and(|why| why.contains("#DIV/0!")));
    }
    Ok(())
}

#[test]
fn a_check_reads_the_header_row_alone_so_broken_rows_below_it_fail_only_at_the_run() -> Result {
    let scratch = Scratch::new();
    let rows = json!([
        ["n"],
        [1],
        r#"<row r="3"><c r="A3"><v>2"#
    ]);
    let path = book(&scratch, &[("cars", rows)])?;
    let pipeline = scan("read_excel", json!({ "path": path }))?;
    assert_eq!(columns(&pipeline)?, text(&["n"]));
    let failed = framed(&pipeline, "scan").map_err(|error| error.to_string());
    assert!(failed.is_err_and(|why| why.contains("Xlsx error")));
    Ok(())
}

#[test]
fn a_type_for_a_column_the_header_lacks_or_a_zone_polars_cannot_parse_is_refused_at_its_place()
-> Result {
    let scratch = Scratch::new();
    let path = book(&scratch, &[("cars", json!([["n"], [1]]))])?;
    let types = json!({ "nope": "Int64" });
    let found = scan_faults(
        "read_excel",
        json!({ "path": path, "schema_overrides": types }),
    )?;
    let why = "Plan scan, at /schema_overrides/nope: the file has no column `nope`";
    assert_eq!(found, [why]);
    let zoned = json!({ "n": { "Datetime": ["Microseconds", { "inner": "Mars/Base" }] } });
    let found = scan_faults(
        "read_excel",
        json!({ "path": path, "schema_overrides": zoned }),
    )?;
    let why = "Args scan, at /schema_overrides/n: Polars knows no time zone `Mars/Base`; write one \
               such as `UTC` or `Europe/Amsterdam`";
    assert_eq!(found, [why]);
    Ok(())
}

#[test]
fn header_row_2_takes_the_names_from_the_third_row_as_rows_count_from_0() -> Result {
    let scratch = Scratch::new();
    let rows = json!([["title"], [], ["n"], [1]]);
    let path = book(&scratch, &[("cars", rows)])?;
    let pipeline = scan("read_excel", json!({ "path": path, "header_row": 2 }))?;
    assert_eq!(columns(&pipeline)?, text(&["n"]));
    let read = framed(&pipeline, "scan")?;
    assert_eq!(texts(&read, "n")?, [Some("1".into())]);
    Ok(())
}

#[test]
fn a_sheet_the_workbook_lacks_is_refused_at_sheet_name_and_a_missing_file_at_path() -> Result {
    let scratch = Scratch::new();
    let path = book(&scratch, &[("cars", json!([["n"]]))])?;
    let found = scan_faults("read_excel", json!({ "path": path, "sheet_name": "nope" }))?;
    let why = "Plan scan, at /sheet_name: there is no sheet `nope`: the workbook has `cars`";
    assert_eq!(found, [why]);
    let gone = inside(&scratch, "gone.xlsx");
    let found = scan_faults("read_excel", json!({ "path": gone }))?;
    let at = found
        .first()
        .ok_or("no fault")?;
    assert!(at.starts_with("Plan scan, at /path: the workbook cannot be read:"));
    Ok(())
}

#[test]
fn an_xls_or_an_ods_workbook_is_refused_at_path_whatever_the_case_of_its_extension() -> Result {
    for path in [
        "book.xls", "open.ods", "BOOK.XLS", "Open.Ods",
    ] {
        let found = scan_faults("read_excel", json!({ "path": path }))?;
        let why = "Args scan, at /path: a workbook ends in `.xlsx`, `.xlsm` or `.xlsb`; \
                   `.xls` and `.ods` are not read, since their header cannot be read \
                   without every row";
        assert_eq!(found, [why], "{path}");
    }
    let scratch = Scratch::new();
    workbook(&scratch, "Report.XLSX", &[("cars", json!([["n"]]))])?;
    let upper = inside(&scratch, "Report.XLSX");
    assert_eq!(
        columns(&scan("read_excel", json!({ "path": upper }))?)?,
        text(&["n"])
    );
    Ok(())
}

#[test]
fn no_sheet_name_reads_the_first_sheet() -> Result {
    let scratch = Scratch::new();
    let sheets = [
        ("first", json!([["a"]])),
        ("second", json!([["b"]])),
    ];
    let path = book(&scratch, &sheets)?;
    assert_eq!(
        columns(&scan("read_excel", json!({ "path": path }))?)?,
        text(&["a"])
    );
    Ok(())
}

#[test]
fn repeated_names_become_name_and_name_duplicated_0_and_one_that_collides_fails_the_run() -> Result
{
    let scratch = Scratch::new();
    let rows = json!([["n", "n", "n"], [1, 2, 3]]);
    let path = book(&scratch, &[("cars", rows)])?;
    let pipeline = scan("read_excel", json!({ "path": path }))?;
    let names = [
        "n",
        "n_duplicated_0",
        "n_duplicated_1",
    ];
    assert_eq!(columns(&pipeline)?, text(&names));
    let read = framed(&pipeline, "scan")?;
    assert_eq!(texts(&read, "n_duplicated_1")?, [Some("3".into())]);
    let rows = json!([
        ["n", "n", "n_duplicated_0"],
        [1, 2, 3]
    ]);
    let path = book(&scratch, &[("cars", rows)])?;
    let pipeline = scan("read_excel", json!({ "path": path }))?;
    assert_eq!(columns(&pipeline)?, text(&["n", "n_duplicated_0"]));
    assert!(framed(&pipeline, "scan").is_err());
    Ok(())
}

#[test]
fn an_empty_sheet_is_a_frame_of_no_columns() -> Result {
    let scratch = Scratch::new();
    let path = book(&scratch, &[("cars", json!([]))])?;
    let pipeline = scan("read_excel", json!({ "path": path }))?;
    assert_eq!(columns(&pipeline)?, []);
    let read = framed(&pipeline, "scan")?;
    assert_eq!((read.width(), read.height()), (0, 0));
    Ok(())
}
