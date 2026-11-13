//! `scan_csv`: every column text from the header alone, types by name, characters, Polars' faults.

use std::fs;
use std::path::Path;

use polaroid_builtins::ScanCsv;
use polaroid_core::{Block, FrameId};
use polars::prelude::*;
use serde_json::{Value, json};

use super::{faults, inside, scan, scanned};
use crate::core_tests::blocks::Scratch;
use crate::{Result, numbers};

/// Writes `text` into the file `name` inside `scratch`, and returns its path as a node writes it.
fn csv(
    scratch: &Scratch,
    name: &str,
    text: &str,
) -> Result<String> {
    let path = inside(scratch, name);
    if let Some(directory) = Path::new(&path).parent() {
        fs::create_dir_all(directory)?;
    }
    fs::write(&path, text)?;
    Ok(path)
}

/// Returns the column `name` of `rows` as texts, `None` where one is null.
fn texts<'a>(
    rows: &'a DataFrame,
    name: &str,
) -> Result<Vec<Option<&'a str>>> {
    Ok(rows
        .column(name)?
        .str()?
        .iter()
        .collect())
}

#[test]
fn scan_csv_reads_every_column_as_text_from_the_header_alone() -> Result {
    let scratch = Scratch::new();
    let path = csv(&scratch, "cases.csv", "a,b\n1,x\n2,y\n")?;
    let read = scanned("scan_csv", json!({ "path": path }))?;
    assert_eq!(read, df!("a" => ["1", "2"], "b" => ["x", "y"])?);
    Ok(())
}

#[test]
fn reads_names_the_path_as_written_a_glob_included() -> Result {
    let block: ScanCsv = serde_json::from_value(json!({ "path": "eu/*.csv" }))?;
    assert_eq!(block.reads(), [Path::new("eu/*.csv")]);
    Ok(())
}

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
fn a_type_for_a_column_the_header_lacks_is_refused_at_its_name() -> Result {
    let scratch = Scratch::new();
    let path = csv(&scratch, "cases.csv", "speed\n1\n")?;
    let misspelt = json!({ "path": path, "schema_overrides": { "sped": "Float64" } });
    let refused = "Plan scan, at /schema_overrides/sped: the header has no column `sped`";
    assert_eq!(faults("scan_csv", misspelt)?, [refused]);
    // a file that is not there is Polars' fault, as without types
    let gone =
        json!({ "path": inside(&scratch, "gone.csv"), "schema_overrides": { "a": "Int64" } });
    let found = faults("scan_csv", gone)?.join("\n");
    assert!(
        found.starts_with("Columns scan: Polars cannot tell its columns: No such file"),
        "{found}"
    );
    Ok(())
}

#[test]
fn try_parse_dates_is_refused_since_every_column_is_text_unless_typed() -> Result {
    let scratch = Scratch::new();
    let path = csv(&scratch, "cases.csv", "day\n2024-01-02\n")?;
    let dates = json!({ "path": path, "options": { "try_parse_dates": true } });
    let refused = "Args scan, at /options/try_parse_dates: every column is text unless typed, so \
                   no date is found: give the column the type `Date` or `Datetime` in \
                   `schema_overrides`";
    assert_eq!(faults("scan_csv", dates)?, [refused]);
    Ok(())
}

#[test]
fn the_separator_the_quote_and_the_end_of_a_line_are_characters() -> Result {
    let scratch = Scratch::new();
    let path = csv(&scratch, "eu.csv", "a;b|1;'x;y'|")?;
    let options = json!({ "separator": ";", "quote_char": "'", "eol_char": "|" });
    let read = scanned("scan_csv", json!({ "path": path, "options": options }))?;
    assert_eq!(texts(&read, "b")?, [Some("x;y")]);
    Ok(())
}

#[test]
fn a_quote_of_null_turns_quoting_off() -> Result {
    let scratch = Scratch::new();
    let path = csv(&scratch, "cases.csv", "a\n\"x\"\n")?;
    let options = json!({ "quote_char": null });
    let read = scanned("scan_csv", json!({ "path": path, "options": options }))?;
    assert_eq!(texts(&read, "a")?, [Some("\"x\"")]);
    Ok(())
}

#[test]
fn a_comment_prefix_is_one_character_in_single_or_a_text_in_multi() -> Result {
    let scratch = Scratch::new();
    let path = csv(&scratch, "cases.csv", "a\n#x\n1\n//y\n")?;
    let read = |prefix: Value| {
        let options = json!({ "comment_prefix": prefix });
        scanned("scan_csv", json!({ "path": path, "options": options }))
    };
    assert_eq!(
        texts(&read(json!({ "Single": "#" }))?, "a")?,
        [Some("1"), Some("//y")]
    );
    assert_eq!(
        texts(&read(json!({ "Multi": "//" }))?, "a")?,
        [Some("#x"), Some("1")]
    );
    Ok(())
}

#[test]
fn a_file_without_a_header_names_its_columns_column_1_column_2() -> Result {
    let scratch = Scratch::new();
    let path = csv(&scratch, "cases.csv", "1,x\n2,y\n")?;
    let types = json!({ "column_1": "Int64" });
    let args = json!({ "path": path, "has_header": false, "schema_overrides": types });
    let read = scanned("scan_csv", args)?;
    assert_eq!(numbers(&read, "column_1")?, [1, 2]);
    assert_eq!(texts(&read, "column_2")?, [Some("x"), Some("y")]);
    Ok(())
}

#[test]
fn a_missing_file_an_empty_file_and_a_glob_of_other_headers_are_faults_at_stage_columns() -> Result
{
    let scratch = Scratch::new();
    csv(&scratch, "empty.csv", "")?;
    csv(&scratch, "eu/one.csv", "a,b\n1,2\n")?;
    csv(&scratch, "eu/two.csv", "a\n1\n")?;
    for (path, why) in [
        ("gone.csv", "No such file or directory"),
        ("empty.csv", "empty CSV"),
        ("eu/*.csv", "schema lengths differ"),
    ] {
        let found = faults("scan_csv", json!({ "path": inside(&scratch, path) }))?.join("\n");
        assert!(
            found.starts_with("Columns scan: Polars cannot tell its columns")
                && found.contains(why),
            "{found}"
        );
    }
    Ok(())
}

#[test]
fn a_ragged_row_or_a_value_that_does_not_fit_its_type_fails_at_the_run_alone() -> Result {
    let scratch = Scratch::new();
    let ragged = json!({ "path": csv(&scratch, "ragged.csv", "a,b\n1,2\n3,4,5\n")? });
    let types = json!({ "a": "Int64" });
    let unfit =
        json!({ "path": csv(&scratch, "unfit.csv", "a\n1\nx\n")?, "schema_overrides": types });
    for (args, why) in [
        (ragged, "found more fields than defined in 'Schema'"),
        (unfit, "could not parse `x` as dtype `i64` at column 'a'"),
    ] {
        assert_eq!(faults("scan_csv", args.clone())?, Vec::<String>::new());
        let failed = scanned("scan_csv", args)
            .err()
            .ok_or("no failure")?
            .to_string();
        assert!(failed.contains(why), "{failed}");
    }
    Ok(())
}
