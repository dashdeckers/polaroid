//! `locate`: after a failed run, the first node that fails alone, or nothing; from kept rows.

use polaroid_core::{Pipeline, Stage};
use polaroid_run::{Mode, locate, run};
use polars::prelude::col;
use serde_json::{Value, json};

use super::{Result, checked, checked_file, frame, node, place, rows};
use crate::blocks::seen;

#[test]
fn locate_names_the_first_node_that_fails_alone() -> Result {
    let (scratch, output) = place()?;
    let missing = scratch
        .0
        .join("missing.csv");
    let some = serde_json::to_value(col("n").gt(0))?;
    let pipeline = checked(json!([
        rows("rows", &[1]),
        node(
            "save",
            "save_csv",
            json!(["rows/frame"]),
            json!({ "path": "rows.csv" })
        ),
        node("file", "scan", json!([]), json!({ "path": missing })),
        node(
            "keep",
            "filter",
            json!(["file/frame"]),
            json!({ "predicates": [some] })
        ),
    ]))?;
    let (asked, writers) = ([frame("keep/frame")?], ["save".into()]);
    let failed = run(&pipeline, &asked, &writers, &output, Mode::Swap).err();
    assert_eq!(failed.and_then(|fault| fault.node), None);
    let found = locate(&pipeline, &asked, &writers).ok_or("no node was found")?;
    assert_eq!((found.node, found.stage), (Some("file".into()), Stage::Run));
    assert!(
        found.why.contains(
            &missing
                .display()
                .to_string()
        )
    );
    Ok(())
}

#[test]
fn locate_returns_nothing_when_no_node_fails_alone() -> Result {
    let (_scratch, output) = place()?;
    let pipeline = checked(json!([
        rows("rows", &[1, -2]),
        node(
            "neg",
            "write_csv",
            json!(["rows/frame"]),
            json!({ "path": "neg.csv" })
        ),
    ]))?;
    let writers = ["neg".into()];
    let failed = run(&pipeline, &[], &writers, &output, Mode::Swap).err();
    assert_eq!(failed.and_then(|fault| fault.node), Some("neg".into()));
    assert_eq!(locate(&pipeline, &[], &writers), None);
    Ok(())
}

#[test]
fn locate_returns_the_first_of_several_failing_nodes_and_writes_nothing() -> Result {
    let (scratch, output) = place()?;
    let missing = scratch
        .0
        .join("missing.csv");
    let more = serde_json::to_value(col("n").gt(1))?;
    let pipeline = checked(json!([
        rows("rows", &[1, 2]),
        node(
            "broke",
            "tally",
            json!(["rows/frame"]),
            json!({ "name": "first", "panics": true })
        ),
        node("file", "scan", json!([]), json!({ "path": missing })),
        node(
            "split",
            "split",
            json!(["broke/frame"]),
            json!({ "predicate": more })
        ),
        node(
            "save",
            "save_csv",
            json!(["split/dropped"]),
            json!({ "path": "low.csv" })
        ),
        node(
            "keep",
            "filter",
            json!(["file/frame"]),
            json!({ "predicates": [more] })
        ),
    ]))?;
    let asked = [
        frame("keep/frame")?,
        frame("split/kept")?,
    ];
    let found = locate(&pipeline, &asked, &["save".into()]).ok_or("no node was found")?;
    assert_eq!(
        (found.node, found.stage),
        (Some("broke".into()), Stage::Panic)
    );
    let found = locate(&pipeline, &asked[..1], &[]).ok_or("no node was found")?;
    assert_eq!(found.node, Some("file".into()));
    assert_eq!(std::fs::read_dir(output.directory())?.count(), 1);
    assert_eq!(
        std::fs::read_dir(
            output
                .directory()
                .join(".polaroid_run")
        )?
        .count(),
        0
    );
    Ok(())
}

/// Returns the pipeline of the numbers 1 to 100, a `tally` `heavy`, `below` and `keep`.
fn under_heavy(
    name: &str,
    keep: Value,
    below: Vec<Value>,
) -> Result<Pipeline> {
    let numbers: Vec<i64> = (1..=100).collect();
    let mut nodes = vec![
        rows("rows", &numbers),
        node(
            "heavy",
            "tally",
            json!(["rows/frame"]),
            json!({ "name": name }),
        ),
    ];
    nodes.extend(below);
    checked_file(json!({ "nodes": nodes, "keep": keep }))
}

/// Returns the sum of the rows the `tally` called `name` saw pass.
fn passed(name: &str) -> usize {
    seen(name)
        .iter()
        .sum()
}

#[test]
fn locating_below_a_kept_frame_computes_its_node_once() -> Result {
    let some = serde_json::to_value(col("n").gt(0))?;
    let below = || {
        vec![
            node(
                "a",
                "filter",
                json!(["heavy/frame"]),
                json!({ "predicates": [some] }),
            ),
            node(
                "b",
                "filter",
                json!(["a/frame"]),
                json!({ "predicates": [some] }),
            ),
        ]
    };
    let asked = [frame("b/frame")?];
    let kept = under_heavy("locate kept", json!(["heavy/frame"]), below())?;
    assert_eq!(locate(&kept, &asked, &[]), None);
    assert_eq!(passed("locate kept"), 100);
    let plain = under_heavy("locate plain", json!([]), below())?;
    assert_eq!(locate(&plain, &asked, &[]), None);
    assert_eq!(passed("locate plain"), 300);
    Ok(())
}

#[test]
fn locate_names_a_kept_frame_whose_rows_differ_from_the_check() -> Result {
    let pipeline = checked_file(json!({ "nodes": [
        rows("rows", &[1, 2]),
        node("lies", "lies", json!(["rows/frame"]), json!({})),
        node("after", "tally", json!(["lies/frame"]), json!({ "name": "locate after lies" })),
    ], "keep": ["lies/frame"] }))?;
    let found = locate(&pipeline, &[frame("after/frame")?], &[]).ok_or("no node was found")?;
    assert_eq!(
        (found.node, found.stage),
        (Some("lies".into()), Stage::Columns)
    );
    Ok(())
}

#[test]
fn locate_names_a_fault_below_a_kept_frame_from_its_kept_rows() -> Result {
    let below = vec![
        node(
            "a",
            "tally",
            json!(["heavy/frame"]),
            json!({ "name": "locate a" }),
        ),
        node(
            "broke",
            "tally",
            json!(["a/frame"]),
            json!({ "name": "locate broke below", "panics": true }),
        ),
    ];
    let pipeline = under_heavy("locate from kept rows", json!(["heavy/frame"]), below)?;
    let found = locate(&pipeline, &[frame("broke/frame")?], &[]).ok_or("no node was found")?;
    assert_eq!(
        (found.node, found.stage),
        (Some("broke".into()), Stage::Panic)
    );
    assert_eq!(passed("locate from kept rows"), 100);
    Ok(())
}
