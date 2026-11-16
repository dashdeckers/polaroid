//! A run that fails: Polars' error, `--locate`, a fault of a node, and a second run at once.

use std::fs;

use polaroid_run::Output;
use serde_json::json;

use super::{names, out, planted, ran};
use crate::{Ran, Result, Scratch, node};

/// Polars' error when the text `x` is read as a whole number.
const NOT_A_NUMBER: &str = "could not parse `x` as dtype `i64` at column 'n' (column number 1)

The current offset in the file is 0 bytes.

You might want to try:
- increasing `infer_schema_length` (e.g. `infer_schema_length=10000`),
- specifying correct dtype with the `schema_overrides` argument
- setting `ignore_errors` to `True`,
- adding `x` to the `null_values` list.

Original error: ```invalid primitive value found during CSV parsing```";

/// The line after a failure of Polars that names no node.
const LOCATE: &str = "Polars does not say which node failed: run again with `--locate` to find \
                      it, which runs each node above the targets alone";

#[test]
fn a_failure_of_polars_ends_with_3_names_no_node_and_tells_of_locate() -> Result {
    let scratch = Scratch::new()?;
    planted(&scratch, "n\n1\n", &[])?;
    ran(&scratch, &[])?;
    scratch.write("plant/rows.csv", "n\nx\n")?;
    let failed = Ran {
        status: Some(3),
        out: String::new(),
        err: format!("{NOT_A_NUMBER}\n{LOCATE}\n"),
    };
    assert_eq!(ran(&scratch, &[])?, failed);
    let out = out(&scratch)?;
    assert_eq!(fs::read_to_string(out.join("rows.csv"))?, "n\n1\n");
    assert_eq!(names(&out.join(".polaroid_run"))?, ["lock", "log"]);
    Ok(())
}

#[test]
fn with_locate_a_failed_run_names_the_first_node_that_fails_alone() -> Result {
    let scratch = Scratch::new()?;
    planted(&scratch, "n\nx\n", &[])?;
    let located = Ran {
        status: Some(3),
        out: String::new(),
        err: format!("{NOT_A_NUMBER}\nthe first node that fails alone: rows: {NOT_A_NUMBER}\n"),
    };
    assert_eq!(ran(&scratch, &["--locate"])?, located);
    Ok(())
}

#[test]
fn a_failed_run_whose_fault_names_a_node_tells_nothing_of_locate() -> Result {
    let scratch = Scratch::new()?;
    planted(&scratch, "n\n1\n", &[])?;
    ran(&scratch, &[])?;
    let written = out(&scratch)?.join("rows.csv");
    let again = json!({ "path": written, "schema_overrides": { "n": "Int64" } });
    let nodes = json!([
        node("again", "scan_csv", json!([]), again),
        node(
            "save",
            "write_csv",
            json!(["again/frame"]),
            json!({ "path": "rows.csv" })
        ),
    ]);
    scratch.pipeline("plant/plant.json", json!({ "nodes": nodes }))?;
    let why = format!(
        "again: reads `{}`, which `save` writes as `rows.csv`\n",
        written.display()
    );
    let refused = Ran {
        status: Some(3),
        out: String::new(),
        err: why,
    };
    assert_eq!(ran(&scratch, &["--locate"])?, refused);
    Ok(())
}

#[test]
fn a_second_run_is_refused_while_the_first_holds_its_log() -> Result {
    let scratch = Scratch::new()?;
    let pipeline = planted(&scratch, "n\n1\n", &[])?;
    let out = out(&scratch)?;
    let first = Output::open(&out, &pipeline)?;
    let _log = first.log()?;
    let refused = Ran {
        status: Some(3),
        out: String::new(),
        err: format!("another run is writing into `{}`\n", out.display()),
    };
    assert_eq!(ran(&scratch, &[])?, refused);
    assert_eq!(names(&out)?, [".polaroid_run"]);
    Ok(())
}
