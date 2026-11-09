//! Polars 0.55.2's optimizer panics on some shared plans, and the run collects them again.

use polaroid_core::caught;
use polaroid_run::{Mode, run};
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

#[test]
fn polars_panics_while_it_plans_a_split_read_three_times_and_the_run_collects_again() -> Result {
    let (_scratch, output) = place()?;
    let numbers: Vec<i64> = (1..=10).collect();
    let half = serde_json::to_value(is_train())?;
    let pipeline = checked(json!([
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
    ]))?;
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
