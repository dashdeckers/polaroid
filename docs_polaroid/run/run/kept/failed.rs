//! Kept frames that fail: a level refused or failed, a panic while Polars plans, the lock held.

use std::collections::HashMap;

use polaroid_core::{NodeId, Stage, caught};
use polaroid_run::{Mode, run, run_with};
use polars::prelude::*;
use serde_json::json;

use super::{csv, levels, on, sorted, tally};
use crate::{Result, checked_file, files, frame, kept, node, place, put, rows};

#[test]
fn a_failed_level_creates_no_target_and_leaves_the_output_directory_as_it_was() -> Result {
    let (scratch, output) = place()?;
    let missing = scratch
        .0
        .join("missing.csv");
    let pipeline = checked_file(json!({ "nodes": [
        rows("rows", &[1, 2]),
        node("source", "scan", json!([]), json!({ "path": missing })),
        csv("neg", "source/frame", "neg.csv"),
        on("save", "save_csv", "rows/frame", json!({ "path": "kept.csv" })),
    ], "keep": ["source/frame"] }))?;
    for name in [
        "kept.csv",
        "neg.csv",
        "notes.txt",
    ] {
        put(
            &output
                .directory()
                .join(name),
            "old",
        )?;
    }
    let before = files(output.directory())?;
    for mode in [Mode::Swap, Mode::Direct] {
        let fault = levels(&pipeline, &["neg", "save"], &output, mode).err();
        let said = fault.map(|fault| {
            (
                fault.stage,
                fault
                    .why
                    .starts_with("collecting the kept frames 'source/frame': "),
            )
        });
        assert_eq!(said, Some((Stage::Run, true)));
        assert_eq!(files(output.directory())?, before);
        assert_eq!(kept(&output)?, ["lock"]);
    }
    Ok(())
}

#[test]
fn a_level_whose_columns_differ_from_the_check_is_refused_with_its_kept_frames_named() -> Result {
    let (_scratch, output) = place()?;
    let pipeline = checked_file(json!({ "nodes": [
        rows("rows", &[1, 2]),
        on("lies", "lies", "rows/frame", json!({})),
        on("save", "save_csv", "lies/frame", json!({ "path": "lies.csv" })),
    ], "keep": ["lies/frame"] }))?;
    let fault = levels(&pipeline, &["save"], &output, Mode::Swap).err();
    let why = "collecting the kept frames 'lies/frame': the run gave the columns n: str, and the \
               check found n: i64"
        .to_owned();
    assert_eq!(
        fault.map(|fault| (fault.node, fault.stage, fault.why)),
        Some((Some("lies".into()), Stage::Columns, why))
    );
    assert_eq!(sorted(&output, "lies.csv"), Vec::<String>::new());
    Ok(())
}

#[test]
fn a_second_run_into_the_output_directory_is_refused_while_a_level_is_collected() -> Result {
    let (_scratch, output) = place()?;
    let pipeline = checked_file(json!({ "nodes": [
        rows("rows", &[1, 2]),
        tally("a", "rows/frame", "locked a"),
        csv("write", "a/frame", "a.csv"),
    ], "keep": ["a/frame"] }))?;
    let other = checked_file(json!({ "nodes": [
        rows("rows", &[1, 2]),
        csv("other", "rows/frame", "other.csv"),
    ] }))?;
    let mut refused = Vec::new();
    run_with(
        &pipeline,
        &[],
        &["write".into()],
        &output,
        Mode::Swap,
        &HashMap::new(),
        |_, _, _, _| {
            refused.push(
                run(&other, &[], &[NodeId::from("other")], &output, Mode::Swap)
                    .err()
                    .map(|fault| fault.why),
            );
        },
    )?;
    let why = format!(
        "another run is writing into `{}`",
        output
            .directory()
            .display()
    );
    assert_eq!(refused, [Some(why)]);
    assert_eq!(sorted(&output, "other.csv"), Vec::<String>::new());
    Ok(())
}

#[test]
fn polars_panicking_while_it_plans_a_level_collects_that_level_again_and_says_so() -> Result {
    let (_scratch, output) = place()?;
    let numbers: Vec<i64> = (1..=10).collect();
    let half = int_range(lit(0), len(), 1, IDX_DTYPE)
        .shuffle(Some(1))
        .cast(DataType::Float64)
        .lt(lit(0.5) * len().cast(DataType::Float64));
    let all = json!({ "predicates": [serde_json::to_value(col("n").gt(0))?] });
    let pipeline = checked_file(json!({ "nodes": [
        rows("rows", &numbers),
        on("split", "split", "rows/frame", json!({ "predicate": serde_json::to_value(half)? })),
        on("a", "filter", "split/kept", all.clone()),
        on("b", "filter", "split/kept", all),
        csv("wd", "split/dropped", "dropped.csv"),
        csv("wa", "a/frame", "a.csv"),
        csv("wb", "b/frame", "b.csv"),
    ], "keep": ["split/dropped", "a/frame", "b/frame"] }))?;
    let level = [
        frame("split/dropped")?,
        frame("a/frame")?,
        frame("b/frame")?,
    ];
    let plans: Vec<DslPlan> = pipeline
        .plans(&level)
        .into_iter()
        .map(|plan| plan.map(|plan| plan.logical_plan))
        .collect::<std::result::Result<_, _>>()?;
    let alone = caught(|| LazyFrame::explain_all(plans, OptFlags::default() | OptFlags::STREAMING));
    assert_eq!(
        alone
            .err()
            .map(|fault| fault.why)
            .as_deref(),
        Some("internal error: entered unreachable code")
    );
    let mut said = Vec::new();
    let writers = ["wd", "wa", "wb"].map(NodeId::from);
    let (_, last) = run_with(
        &pipeline,
        &[],
        &writers,
        &output,
        Mode::Swap,
        &HashMap::new(),
        |frames, _, _, unshared| {
            said.push((frames.to_vec(), unshared));
        },
    )?;
    assert_eq!(said, [(level.to_vec(), true)]);
    assert!(!last);
    assert_eq!(sorted(&output, "a.csv").len(), 6);
    Ok(())
}
