//! A failed run: in swap mode nothing changes, in direct mode what was written stays.

use polaroid_core::{Pipeline, Stage};
use polaroid_run::{Mode, Output, run};
use polars::prelude::col;
use serde_json::json;

use crate::{Result, checked, files, kept, node, place, put, rows, text};

/// Returns a pipeline that sinks `kept.csv`, writes `neg.csv` from `source`, and writes `each`.
fn writing(source: serde_json::Value) -> Result<Pipeline> {
    checked(json!([
        rows("rows", &[1, -2]),
        source,
        node(
            "save",
            "save_csv",
            json!(["rows/frame"]),
            json!({ "path": "kept.csv" })
        ),
        node(
            "neg",
            "write_csv",
            json!(["source/frame"]),
            json!({ "path": "neg.csv" })
        ),
        node(
            "each",
            "write_each",
            json!(["rows/frame"]),
            json!({ "directory": "each" })
        ),
    ]))
}

/// Puts the old targets and a file of the person's own into `output`.
fn old(output: &Output) -> Result {
    for name in [
        "kept.csv",
        "neg.csv",
        "each/9.txt",
        "notes.txt",
    ] {
        put(
            &output
                .directory()
                .join(name),
            "old",
        )?;
    }
    Ok(())
}

#[test]
fn a_swap_run_that_fails_in_the_collect_or_in_a_write_leaves_every_old_target() -> Result {
    let (scratch, output) = place()?;
    old(&output)?;
    let missing = scratch
        .0
        .join("missing.csv");
    let in_collect = writing(node(
        "source",
        "scan",
        json!([]),
        json!({ "path": missing }),
    ))?;
    let all = serde_json::to_value(col("n").lt(10))?;
    let in_write = writing(node(
        "source",
        "filter",
        json!(["rows/frame"]),
        json!({ "predicates": [all] }),
    ))?;
    let before = files(output.directory())?;
    let writers = [
        "save".into(),
        "neg".into(),
        "each".into(),
    ];
    for (pipeline, node) in [
        (in_collect, None),
        (in_write, Some("neg".into())),
    ] {
        let fault = run(&pipeline, &[], &writers, &output, Mode::Swap).err();
        assert_eq!(
            fault.map(|fault| (fault.stage, fault.node)),
            Some((Stage::Run, node))
        );
        assert_eq!(files(output.directory())?, before);
        assert_eq!(kept(&output)?, ["lock"]);
    }
    Ok(())
}

#[test]
fn a_direct_run_that_fails_in_a_write_leaves_what_it_wrote() -> Result {
    let (_scratch, output) = place()?;
    old(&output)?;
    let all = serde_json::to_value(col("n").lt(10))?;
    let pipeline = writing(node(
        "source",
        "filter",
        json!(["rows/frame"]),
        json!({ "predicates": [all] }),
    ))?;
    let writers = [
        "save".into(),
        "neg".into(),
        "each".into(),
    ];
    let fault = run(&pipeline, &[], &writers, &output, Mode::Direct).err();
    assert_eq!(
        fault.map(|fault| (fault.node, fault.row)),
        Some((Some("neg".into()), Some(1)))
    );
    let at = |name: &str| {
        text(
            &output
                .directory()
                .join(name),
        )
    };
    assert_eq!(at("kept.csv"), Some("n\n1\n-2\n".to_owned()));
    assert_eq!(at("neg.csv"), Some(String::new()));
    assert_eq!(at("each/9.txt"), Some("old".to_owned()));
    assert_eq!(at("notes.txt"), Some("old".to_owned()));
    Ok(())
}
