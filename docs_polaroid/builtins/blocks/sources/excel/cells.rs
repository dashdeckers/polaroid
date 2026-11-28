//! The cells of a sheet: numbers, errors, dates with their time, spans, and columns of mixed kinds.

use serde_json::json;

use super::{book, texts};
use crate::blocks::sources::{framed, inside, scan};
use crate::core_tests::blocks::Scratch;
use crate::workbooks::workbook_with;
use crate::{Result, numbers_or_nulls};

#[test]
fn a_whole_number_reads_3_wherever_it_stands_and_a_fraction_as_polars_writes_it() -> Result {
    let scratch = Scratch::new();
    let rows = json!([
        ["whole", "mixed"],
        [3, 3],
        [4.0, 3.25],
        [1e16, null]
    ]);
    let path = book(&scratch, &[("cars", rows)])?;
    let read = framed(&scan("read_excel", json!({ "path": path }))?, "scan")?;
    assert_eq!(
        texts(&read, "whole")?,
        [
            Some("3".into()),
            Some("4".into()),
            Some("10000000000000000".into())
        ]
    );
    assert_eq!(
        texts(&read, "mixed")?,
        [
            Some("3".into()),
            Some("3.25".into()),
            None
        ]
    );
    Ok(())
}

#[test]
fn an_error_cell_reads_as_its_text() -> Result {
    let scratch = Scratch::new();
    let rows = json!([["n"], [1], [{ "error": "#DIV/0!" }]]);
    let path = book(&scratch, &[("cars", rows)])?;
    let read = framed(&scan("read_excel", json!({ "path": path }))?, "scan")?;
    assert_eq!(
        texts(&read, "n")?,
        [
            Some("1".into()),
            Some("#DIV/0!".into())
        ]
    );
    Ok(())
}

#[test]
fn a_type_given_by_name_casts_the_column_a_date_keeps_its_time_and_a_zone_takes_it_as_utc() -> Result
{
    let scratch = Scratch::new();
    let noon = json!({ "date": 45306.5 });
    let rows = json!([["n", "t", "z"], [1, noon, noon], [2, { "date": 45307 }, null]]);
    let path = book(&scratch, &[("cars", rows)])?;
    let zoned = json!({ "Datetime": ["Milliseconds", { "inner": "Europe/Amsterdam" }] });
    let types = json!({ "n": "Int64", "t": { "Datetime": ["Milliseconds", null] }, "z": zoned });
    let pipeline = scan(
        "read_excel",
        json!({ "path": path, "schema_overrides": types }),
    )?;
    let read = framed(&pipeline, "scan")?;
    assert_eq!(numbers_or_nulls(&read, "n")?, [Some(1), Some(2)]);
    let day = 86_400_000;
    let noon = 19_737 * day + day / 2;
    assert_eq!(
        numbers_or_nulls(&read, "t")?,
        [Some(noon), Some(19_738 * day)]
    );
    assert_eq!(numbers_or_nulls(&read, "z")?, [Some(noon), None]);
    Ok(())
}

#[test]
fn a_date_and_a_time_of_day_read_as_datetimes_as_text_when_untyped_and_a_time_takes_the_time()
-> Result {
    let scratch = Scratch::new();
    let rows = json!([["t"], [{ "date": 45306 }], [{ "time": 0.5 }]]);
    let path = book(&scratch, &[("cars", rows)])?;
    let read = framed(&scan("read_excel", json!({ "path": path }))?, "scan")?;
    let shown = [
        Some("2024-01-15 00:00:00".into()),
        Some("1899-12-31 12:00:00".into()),
    ];
    assert_eq!(texts(&read, "t")?, shown);
    let typed = json!({ "path": path, "schema_overrides": { "t": "Time" } });
    let read = framed(&scan("read_excel", typed)?, "scan")?;
    let noon = 43_200_000_000_000;
    assert_eq!(numbers_or_nulls(&read, "t")?, [Some(0), Some(noon)]);
    Ok(())
}

#[test]
fn each_cell_of_an_untyped_column_reads_as_its_own_text_whatever_its_neighbours() -> Result {
    let scratch = Scratch::new();
    let rows = json!([
        ["at", "n", "took"],
        [{ "date": 45306.5 }, 3, { "span": 1.5 }],
        [45307, true, null]
    ]);
    let path = book(&scratch, &[("cars", rows)])?;
    let read = framed(&scan("read_excel", json!({ "path": path }))?, "scan")?;
    let at = [
        Some("2024-01-15 12:00:00".into()),
        Some("45307".into()),
    ];
    assert_eq!(texts(&read, "at")?, at);
    let n = [
        Some("3".into()),
        Some("true".into()),
    ];
    assert_eq!(texts(&read, "n")?, n);
    assert_eq!(texts(&read, "took")?, [Some("1d 12h".into()), None]);
    Ok(())
}

#[test]
fn a_typed_column_of_mixed_kinds_is_cast_from_text_and_fails_the_run_naming_it() -> Result {
    let scratch = Scratch::new();
    let rows = json!([["at"], [{ "date": 45306.5 }], [45307]]);
    let path = book(&scratch, &[("cars", rows)])?;
    let types = json!({ "at": { "Datetime": ["Microseconds", null] } });
    let pipeline = scan(
        "read_excel",
        json!({ "path": path, "schema_overrides": types }),
    )?;
    let failed = framed(&pipeline, "scan").map_err(|error| error.to_string());
    assert!(failed.is_err_and(|why| why.contains("column 'at'") && why.contains("45307")));
    Ok(())
}

#[test]
fn a_1904_workbook_counts_from_1904_and_excels_1900_02_29_reads_1900_02_28() -> Result {
    let scratch = Scratch::new();
    let rows = json!([["t"], [{ "date": 0 }]]);
    let system = r#"<workbookPr date1904="1"/>"#;
    workbook_with(&scratch, "1904.xlsx", system, &[("cars", rows)])?;
    let types = json!({ "t": { "Datetime": ["Milliseconds", null] } });
    let args = json!({ "path": inside(&scratch, "1904.xlsx"), "schema_overrides": types });
    let day = 86_400_000;
    let read = framed(&scan("read_excel", args)?, "scan")?;
    assert_eq!(numbers_or_nulls(&read, "t")?, [Some(-24_107 * day)]);
    let rows = json!([["t"], [{ "date": 60 }], [{ "date": 61 }]]);
    let path = book(&scratch, &[("cars", rows)])?;
    let args = json!({ "path": path, "schema_overrides": types });
    let read = framed(&scan("read_excel", args)?, "scan")?;
    let days = [
        Some(-25_509 * day),
        Some(-25_508 * day),
    ];
    assert_eq!(numbers_or_nulls(&read, "t")?, days);
    Ok(())
}
