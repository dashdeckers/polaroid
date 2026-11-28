//! `scan_csv`'s `schema_overrides`: the types a column is read as, zones, and those that fail.

use polaroid_core::FrameId;
use polars::prelude::*;
use serde_json::json;

use super::csv;
use crate::blocks::sources::{inside, scan, scan_faults, scanned};
use crate::core_tests::blocks::Scratch;
use crate::{Result, numbers};

#[test]
fn schema_overrides_reads_each_column_it_names_as_its_type() -> Result {
    let scratch = Scratch::new();
    let path = csv(
        &scratch,
        "cases.csv",
        "n,day,at\n1,2024-01-02,2024-01-02 03:04:05\n",
    )?;
    let at = json!({ "Datetime": ["Milliseconds", null] });
    let types = json!({ "n": "Int64", "day": "Date", "at": at });
    let pipeline = scan(
        "scan_csv",
        json!({ "path": path, "schema_overrides": types }),
    )?;
    let columns = pipeline.columns(&FrameId::new("scan".into(), "frame"))?;
    let kinds: Vec<&DataType> = columns
        .iter_values()
        .collect();
    let millis = DataType::Datetime(TimeUnit::Milliseconds, None);
    assert_eq!(
        kinds,
        [
            &DataType::Int64,
            &DataType::Date,
            &millis
        ]
    );
    let read = scanned(
        "scan_csv",
        json!({ "path": path, "schema_overrides": types }),
    )?;
    assert_eq!(numbers(&read, "n")?, [1]);
    Ok(())
}

#[test]
fn a_type_for_a_column_the_file_lacks_is_refused_at_its_name() -> Result {
    let scratch = Scratch::new();
    let path = csv(&scratch, "cases.csv", "speed\n1\n")?;
    let misspelt = json!({ "path": path, "schema_overrides": { "sped": "Float64" } });
    let refused = "Plan scan, at /schema_overrides/sped: the file has no column `sped`";
    assert_eq!(scan_faults("scan_csv", misspelt)?, [refused]);
    // a file that is not there is Polars' fault, as without types
    let gone =
        json!({ "path": inside(&scratch, "gone.csv"), "schema_overrides": { "a": "Int64" } });
    let found = scan_faults("scan_csv", gone)?.join("\n");
    assert!(
        found.starts_with("Columns scan: Polars cannot tell its columns: No such file"),
        "{found}"
    );
    Ok(())
}

#[test]
fn a_zone_is_an_object_and_naive_text_in_a_zoned_column_is_read_as_utc() -> Result {
    let scratch = Scratch::new();
    let path = csv(&scratch, "at.csv", "at\n2024-01-02 03:04:05\n")?;
    let zoned = json!({ "Datetime": ["Microseconds", { "inner": "Europe/Amsterdam" }] });
    let args = json!({ "path": path, "schema_overrides": { "at": zoned } });
    let read = scanned("scan_csv", args)?;
    let at = read
        .column("at")?
        .datetime()?;
    assert_eq!(at.physical().get(0), Some(1_704_164_645_000_000));
    Ok(())
}

#[test]
fn a_zone_that_polars_cannot_parse_is_refused_at_its_column() -> Result {
    let scratch = Scratch::new();
    let path = csv(&scratch, "at.csv", "at\n2024-01-02 03:04:05\n")?;
    let mars = json!({ "Datetime": ["Microseconds", { "inner": "Mars/Base" }] });
    let args = json!({ "path": path, "schema_overrides": { "at": mars } });
    assert_eq!(
        scan_faults("scan_csv", args)?,
        [
            "Args scan, at /schema_overrides/at: Polars knows no time zone `Mars/Base`; write one \
          such as `UTC` or `Europe/Amsterdam`"
        ]
    );
    Ok(())
}

#[test]
fn a_nested_binary_null_or_duration_type_passes_the_check_and_fails_at_the_run_as_in_python()
-> Result {
    let scratch = Scratch::new();
    let path = csv(&scratch, "v.csv", "v\n5\n")?;
    for kind in [
        json!({ "Duration": "Milliseconds" }),
        json!({ "List": "Int64" }),
        json!("Binary"),
        json!("Null"),
    ] {
        let args = json!({ "path": path, "schema_overrides": { "v": kind } });
        assert_eq!(
            scan_faults("scan_csv", args.clone())?,
            Vec::<String>::new(),
            "{kind}"
        );
        let failed = scanned("scan_csv", args)
            .err()
            .ok_or("no failure")?
            .to_string();
        assert!(
            failed.contains("unsupported data type when reading CSV"),
            "{failed}"
        );
    }
    Ok(())
}
