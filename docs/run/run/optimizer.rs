//! Polars 0.55.2's optimizer panics on some shared plans, and the run collects them again.

use std::collections::HashMap;

use polaroid_core::{Pipeline, caught};
use polaroid_run::{Mode, collect_with, run, run_with};
use polars::prelude::*;
use serde_json::json;

use crate::{Result, checked, frame, node, place, rows};

/// Returns true for a seeded half of the rows.
fn is_train() -> Expr {
    int_range(lit(0), len(), 1, IDX_DTYPE)
        .shuffle(Some(1))
        .cast(DataType::Float64)
        .lt(lit(0.5) * len().cast(DataType::Float64))
}

/// Returns the numbers 1 to 10 split in two halves, and a sink of the kept half.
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
    ]))
}

#[test]
fn polars_panics_while_it_plans_a_split_read_three_times_and_the_run_collects_again() -> Result {
    let (_scratch, output) = place()?;
    let pipeline = split_saved()?;
    let (dropped, kept) = (frame("split/dropped")?, frame("split/kept")?);
    // the dropped rows, the kept rows, and the kept rows again for the sink
    let plans: Vec<DslPlan> = pipeline
        .plans(&[
            dropped.clone(),
            kept.clone(),
            kept.clone(),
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
    let frames = run(
        &pipeline,
        &[dropped, kept],
        &["save".into()],
        &output,
        Mode::Swap,
    )?;
    let heights: Vec<usize> = frames
        .iter()
        .map(DataFrame::height)
        .collect();
    assert_eq!(heights, [5, 5]);
    Ok(())
}

#[test]
fn a_collect_that_polars_ran_without_sharing_says_so_and_an_ordinary_one_does_not() -> Result {
    let (_scratch, output) = place()?;
    let pipeline = split_saved()?;
    let (dropped, kept) = (frame("split/dropped")?, frame("split/kept")?);
    let ran = |frames: &[_]| {
        run_with(
            &pipeline,
            frames,
            &["save".into()],
            &output,
            Mode::Swap,
            &HashMap::new(),
            |_, _, _, _| (),
        )
        .map(|(_, unshared)| unshared)
    };
    assert!(ran(&[dropped, kept])?);
    assert!(!ran(&[])?);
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
