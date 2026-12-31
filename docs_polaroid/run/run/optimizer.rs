//! Polars 0.55.2's optimizer panics on some shared plans, and the run collects them again.

use std::collections::HashMap;

use polaroid_core::{NodeId, Pipeline, caught};
use polaroid_run::{collect_with, run, run_with};
use polars::prelude::*;
use serde_json::json;

use crate::{Result, checked, frame, node, place, rows, text};

/// Returns true for a seeded half of the rows.
fn is_train() -> Expr {
    int_range(lit(0), len(), 1, IDX_DTYPE)
        .shuffle(Some(1))
        .cast(DataType::Float64)
        .lt(lit(0.5) * len().cast(DataType::Float64))
}

/// Returns the numbers 1 to 10 split in two halves, a writer of each, and a sink of the kept half.
fn split_saved() -> Result<Pipeline> {
    let numbers: Vec<i64> = (1..=10).collect();
    let half = serde_json::to_value(is_train())?;
    checked(json!([
        rows("rows", &numbers),
        node(
            "split",
            "split",
            json!(["rows/frame"]),
            json!({ "predicate": half })
        ),
        node(
            "save",
            "save_csv",
            json!(["split/kept"]),
            json!({ "path": "kept.csv" })
        ),
        node(
            "low",
            "write_csv",
            json!(["split/dropped"]),
            json!({ "path": "low.csv" })
        ),
        node(
            "high",
            "write_csv",
            json!(["split/kept"]),
            json!({ "path": "high.csv" })
        ),
    ]))
}

#[test]
fn polars_panics_while_it_plans_a_split_read_three_times_and_the_run_collects_again() -> Result {
    let (_scratch, output) = place()?;
    let pipeline = split_saved()?;
    // the dropped rows, the kept rows, and the kept rows again for the sink
    let plans: Vec<DslPlan> = pipeline
        .plans(&[
            frame("low/frame")?,
            frame("high/frame")?,
            frame("save/frame")?,
        ])
        .into_iter()
        .map(|plan| plan.map(|plan| plan.logical_plan))
        .collect::<std::result::Result<_, _>>()?;
    let alone = caught(|| {
        LazyFrame::collect_all_with_engine(plans, Engine::Streaming, OptFlags::default())
    });
    let why = alone
        .err()
        .map(|fault| fault.why);
    assert_eq!(
        why.as_deref(),
        Some("internal error: entered unreachable code")
    );
    run(
        &pipeline,
        &[
            "low".into(),
            "high".into(),
            "save".into(),
        ],
        &output,
    )?;
    for name in [
        "low.csv", "high.csv", "kept.csv",
    ] {
        let rows = text(
            &output
                .directory()
                .join(name),
        )
        .ok_or("the file is written")?;
        assert_eq!(rows.lines().count(), 6, "{name}");
    }
    Ok(())
}

#[test]
fn a_collect_that_polars_ran_without_sharing_says_so_and_an_ordinary_one_does_not() -> Result {
    let (_scratch, output) = place()?;
    let pipeline = split_saved()?;
    let ran = |writers: &[NodeId]| {
        run_with(
            &pipeline,
            writers,
            &output,
            &HashMap::new(),
            |_, _, _, _| (),
        )
    };
    assert!(ran(&[
        "low".into(),
        "high".into(),
        "save".into()
    ])?);
    assert!(!ran(&["save".into()])?);
    Ok(())
}

#[test]
fn collect_with_says_when_polars_ran_without_sharing_as_run_with_does() -> Result {
    let pipeline = split_saved()?;
    let (dropped, kept) = (frame("split/dropped")?, frame("split/kept")?);
    let unshared = |frames: &[_]| {
        collect_with(
            &pipeline,
            frames,
            &HashMap::new(),
            &HashMap::new(),
            |_, _, _, _| (),
        )
        .map(|(_, unshared)| unshared)
    };
    assert!(unshared(&[
        dropped,
        kept.clone(),
        kept.clone()
    ])?);
    assert!(!unshared(&[kept])?);
    Ok(())
}
