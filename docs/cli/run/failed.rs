//! A run that fails: Polars' error, `--locate`, a fault of a node, and a second run at once.

use std::fs::{self, OpenOptions};
use std::io::Write;

use polaroid_run::Output;
use serde_json::json;

use super::{collecting, names, out, planted, ran};
use crate::{Ran, Result, Scratch, node};

/// The line after a failure of Polars that names no node.
const LOCATE: &str = "Polars does not say which node failed: run again with `--locate` to find \
                      it, which runs each node above the targets alone";

#[test]
fn a_failure_of_polars_ends_with_3_names_no_node_and_tells_of_locate() -> Result {
    let scratch = Scratch::new()?;
    planted(&scratch, "n\n1\n", &[])?;
    ran(&scratch, &[])?;
    scratch.write("plant/rows.csv", "n\nx\n")?;
    let failed = ran(&scratch, &[])?;
    assert_eq!(failed.status, Some(3));
    let polars = failed
        .err
        .strip_suffix(&format!("\n{LOCATE}\n"))
        .ok_or("the line about `--locate` comes last")?;
    assert!(polars.contains("`x`") && !polars.starts_with("rows"));
    let out = out(&scratch)?;
    assert_eq!(fs::read_to_string(out.join("rows.csv"))?, "n\n1\n");
    assert_eq!(names(&out.join(".polaroid_run"))?, ["lock", "log"]);
    Ok(())
}

#[test]
fn with_locate_a_failed_run_names_the_first_node_that_fails_alone() -> Result {
    let scratch = Scratch::new()?;
    let s = json!({ "Column": "s" });
    let strict =
        json!({ "Cast": { "expr": s, "dtype": { "Literal": "Int64" }, "options": "Strict" } });
    let nodes = json!([
        node(
            "rows",
            "table",
            json!([]),
            json!({ "rows": { "s": ["1", "x", "3"] } })
        ),
        node(
            "keep",
            "select",
            json!(["rows/frame"]),
            json!({ "exprs": [s] })
        ),
        node(
            "cast",
            "select",
            json!(["keep/frame"]),
            json!({ "exprs": [strict] })
        ),
        node(
            "again",
            "select",
            json!(["cast/frame"]),
            json!({ "exprs": [s] })
        ),
        node(
            "save",
            "write_csv",
            json!(["again/frame"]),
            json!({ "path": "s.csv" })
        ),
    ]);
    scratch.pipeline("plant/plant.json", json!({ "nodes": nodes }))?;
    let located = ran(&scratch, &["--locate"])?;
    assert_eq!(located.status, Some(3));
    let last = located
        .err
        .lines()
        .last()
        .unwrap_or_default();
    assert!(last.starts_with("the first node that fails alone: cast: "));
    Ok(())
}

#[test]
fn a_refusal_of_the_output_directory_tells_nothing_of_locate_and_looks_for_no_node() -> Result {
    let scratch = Scratch::new()?;
    planted(&scratch, "n\n1\n", &[])?;
    ran(&scratch, &[])?;
    let out = out(&scratch)?;
    let lock = OpenOptions::new()
        .write(true)
        .open(out.join(".polaroid_run/lock"))?;
    lock.try_lock()?;
    let locked = Ran {
        status: Some(3),
        out: String::new(),
        err: format!("another run is writing into `{}`\n", out.display()),
    };
    assert_eq!(ran(&scratch, &["--locate"])?, locked);
    drop(lock);
    let old = out.join(".polaroid_run/old");
    scratch.write("plant/out/.polaroid_run/old/rows.csv", "n\n0\n")?;
    let waiting = Ran {
        status: Some(3),
        out: String::new(),
        err: format!(
            "old targets of an earlier run are in `{}`: a person must check them and empty that \
             directory\n",
            old.display()
        ),
    };
    assert_eq!(ran(&scratch, &["--locate"])?, waiting);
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
    let mut log = first.log()?;
    log.write_all(b"the first run's line\n")?;
    let refused = Ran {
        status: Some(3),
        out: String::new(),
        err: format!("another run is writing into `{}`\n", out.display()),
    };
    assert_eq!(ran(&scratch, &[])?, refused);
    assert_eq!(names(&out)?, [".polaroid_run"]);
    let kept = fs::read_to_string(out.join(".polaroid_run/log"))?;
    assert_eq!(kept, "the first run's line\n");
    Ok(())
}

#[test]
fn a_failed_level_names_the_kept_frames_it_was_collecting_and_writes_nothing() -> Result {
    let scratch = Scratch::new()?;
    collecting(&scratch, "n\nx\n", &[], &["rows/frame"])?;
    let failed = ran(&scratch, &[])?;
    assert_eq!(failed.status, Some(3));
    assert!(
        failed
            .err
            .starts_with("collecting the kept frames 'rows/frame': ")
    );
    assert!(
        failed
            .err
            .ends_with(&format!("\n{LOCATE}\n"))
    );
    assert_eq!(names(&out(&scratch)?)?, [".polaroid_run"]);
    Ok(())
}
