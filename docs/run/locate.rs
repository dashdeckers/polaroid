//! `locate`: after a failed run, the first node that fails alone, or nothing.

use polaroid_core::Stage;
use polaroid_run::{Mode, locate, run};
use polars::prelude::col;
use serde_json::json;

use super::{Result, checked, frame, node, place, rows};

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
