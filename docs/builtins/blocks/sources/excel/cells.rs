//! The cells of a sheet: whole numbers, floats, errors, and dates with their time.

use serde_json::json;

use super::{book, texts};
use crate::blocks::sources::{framed, scan};
use crate::core_tests::blocks::Scratch;
use crate::{Result, numbers_or_nulls};

#[test]
fn a_whole_number_reads_3_and_beside_a_fraction_3_0_as_polars_writes_a_float() -> Result {
    let scratch = Scratch::new();
    let rows = json!([
        ["whole", "mixed"],
        [3, 3],
        [4.0, 3.25]
    ]);
    let path = book(&scratch, &[("cars", rows)])?;
    let read = framed(&scan("read_excel", json!({ "path": path }))?, "scan")?;
    assert_eq!(
        texts(&read, "whole")?,
        [
            Some("3".into()),
            Some("4".into())
        ]
    );
    assert_eq!(
        texts(&read, "mixed")?,
        [
            Some("3.0".into()),
            Some("3.25".into())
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
fn a_type_given_by_name_casts_the_column_and_a_date_keeps_its_time() -> Result {
    let scratch = Scratch::new();
    let rows = json!([["n", "t"], [1, { "date": 45306.5 }], [2, { "date": 45307 }]]);
    let path = book(&scratch, &[("cars", rows)])?;
    let types = json!({ "n": "Int64", "t": { "Datetime": ["Milliseconds", null] } });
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
    Ok(())
}

#[test]
fn a_date_and_a_time_of_day_read_as_datetimes_and_as_text_when_untyped() -> Result {
    let scratch = Scratch::new();
    let rows = json!([["t"], [{ "date": 45306 }], [{ "time": 0.5 }]]);
    let path = book(&scratch, &[("cars", rows)])?;
    let read = framed(&scan("read_excel", json!({ "path": path }))?, "scan")?;
    let shown = [
        Some("2024-01-15 00:00:00.000".into()),
        Some("1899-12-31 12:00:00.000".into()),
    ];
    assert_eq!(texts(&read, "t")?, shown);
    Ok(())
}
