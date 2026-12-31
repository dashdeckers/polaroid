//! `run`: the frames asked, in order, the targets written, shared work done once, and its faults.

mod asked;
mod chain;
mod failed;
mod kept;
mod optimizer;
mod sinks;
mod without;
mod writes;

use polaroid_core::Stage;
use polaroid_run::{collect, run};
use polars::prelude::col;
use serde_json::json;

use super::{Result, checked, frame, kept, node, numbers, place, put, rows, text};
use crate::blocks::seen;

#[test]
fn the_frames_come_back_in_the_order_asked_and_the_targets_are_written() -> Result {
    let (_scratch, output) = place()?;
    let more = serde_json::to_value(col("n").gt(1))?;
    let pipeline = checked(json!([
        rows("rows", &[3, 1, 2]),
        node(
            "split",
            "split",
            json!(["rows/frame"]),
            json!({ "predicate": more })
        ),
        node(
            "save",
            "save_csv",
            json!(["split/kept"]),
            json!({ "path": "kept.csv" })
        ),
        node(
            "write",
            "write_csv",
            json!(["split/dropped"]),
            json!({ "path": "low/rows.csv" })
        ),
        node(
            "each",
            "write_each",
            json!(["rows/frame"]),
            json!({ "directory": "each" })
        ),
    ]))?;
    let asked = [
        frame("split/dropped")?,
        frame("rows/frame")?,
        frame("split/kept")?,
    ];
    let writers = [
        "save".into(),
        "write".into(),
        "each".into(),
    ];
    run(&pipeline, &writers, &output)?;
    let got: Vec<Vec<i64>> = collect(&pipeline, &asked)?
        .iter()
        .map(numbers)
        .collect::<Result<_>>()?;
    assert_eq!(
        got,
        [
            vec![1],
            vec![3, 1, 2],
            vec![3, 2]
        ]
    );
    let at = |name: &str| {
        text(
            &output
                .directory()
                .join(name),
        )
    };
    assert_eq!(at("kept.csv"), Some("n\n3\n2\n".to_owned()));
    assert_eq!(at("low/rows.csv"), Some("n\n1\n".to_owned()));
    assert_eq!(at("each/2.txt"), Some("2".to_owned()));
    Ok(())
}

#[test]
fn a_part_that_several_frames_share_is_computed_once_and_planned_once() -> Result {
    let (_scratch, output) = place()?;
    let more = serde_json::to_value(col("n").gt(1))?;
    let pipeline = checked(json!([
        rows("rows", &[1, 2, 3]),
        node(
            "tally",
            "tally",
            json!(["rows/frame"]),
            json!({ "name": "shared" })
        ),
        node(
            "more",
            "filter",
            json!(["tally/frame"]),
            json!({ "predicates": [more] })
        ),
        node(
            "save",
            "save_csv",
            json!(["tally/frame"]),
            json!({ "path": "rows.csv" })
        ),
        node(
            "all",
            "write_csv",
            json!(["tally/frame"]),
            json!({ "path": "all.csv" })
        ),
        node(
            "few",
            "write_csv",
            json!(["more/frame"]),
            json!({ "path": "few.csv" })
        ),
    ]))?;
    let writers = [
        "all".into(),
        "few".into(),
        "save".into(),
    ];
    let planned = seen("shared plans").len();
    run(&pipeline, &writers, &output)?;
    assert_eq!(
        seen("shared")
            .iter()
            .sum::<usize>(),
        3
    );
    // the pipeline is asked for its plans once in a run
    assert_eq!(seen("shared plans").len(), planned + 1);
    Ok(())
}

#[test]
fn a_frame_whose_columns_differ_from_the_check_is_a_fault_at_stage_columns() -> Result {
    let (_scratch, output) = place()?;
    let pipeline = checked(json!([
        rows("rows", &[1]),
        node("lies", "lies", json!(["rows/frame"]), json!({})),
        node(
            "write",
            "noted",
            json!(["lies/frame"]),
            json!({ "path": "lies.csv", "name": "lied" })
        ),
    ]))?;
    let asked = collect(&pipeline, &[frame("lies/frame")?]).err();
    let written = run(&pipeline, &["write".into()], &output).err();
    let why = "the run gave the columns n: str, and the check found n: i64".to_owned();
    for (fault, node) in [
        (asked, "lies"),
        (written, "write"),
    ] {
        assert_eq!(
            fault.map(|fault| (fault.node, fault.stage, fault.why)),
            Some((Some(node.into()), Stage::Columns, why.clone()))
        );
    }
    assert_eq!(seen("lied"), Vec::<usize>::new());
    Ok(())
}

#[test]
fn an_error_or_panic_of_polars_names_no_node_and_a_fault_of_a_target_names_its_writer() -> Result {
    let (scratch, output) = place()?;
    let missing = scratch
        .0
        .join("missing.csv");
    let pipeline = checked(json!([
        node("file", "scan", json!([]), json!({ "path": missing })),
        rows("rows", &[1]),
        node(
            "broke",
            "tally",
            json!(["rows/frame"]),
            json!({ "name": "broke", "panics": true })
        ),
        node(
            "save",
            "save_csv",
            json!(["rows/frame"]),
            json!({ "path": "day/rows.csv" })
        ),
        node(
            "read",
            "save_csv",
            json!(["file/frame"]),
            json!({ "path": "read.csv" })
        ),
        node(
            "tallied",
            "save_csv",
            json!(["broke/frame"]),
            json!({ "path": "tallied.csv" })
        ),
    ]))?;
    let failed = |writer: &str| run(&pipeline, &[writer.into()], &output).err();
    let polars = failed("read").ok_or("the scan did not fail")?;
    assert_eq!((polars.node, polars.stage), (None, Stage::Run));
    assert!(
        polars.why.contains(
            &missing
                .display()
                .to_string()
        )
    );
    let panic = failed("tallied").ok_or("the tally did not panic")?;
    assert_eq!((panic.node, panic.stage), (None, Stage::Panic));
    assert!(
        panic
            .why
            .contains("tally broke")
    );
    put(
        &output
            .directory()
            .join("day"),
        "a file",
    )?;
    let target = failed("save").map(|fault| (fault.node, fault.why));
    let why = "cannot write `day/rows.csv`: `day` is a link or a file, where a directory must be";
    assert_eq!(target, Some((Some("save".into()), why.to_owned())));
    assert_eq!(kept(&output)?, ["lock"]);
    Ok(())
}
