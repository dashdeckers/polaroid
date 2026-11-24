//! Polars' side of a run: a sink into a file polaroid created, and every plan streamed at once.

use std::fs::File;
use std::sync::{Arc, Mutex};

use polaroid_core::{Fault, Stage, caught};
use polars::io::utils::file::Writable;
use polars::prelude::*;

/// Returns `plan` with Polars sinking its rows in `format` into the open file `to`.
pub(crate) fn sunk(
    plan: LazyFrame,
    format: &FileWriteFormat,
    to: File,
) -> PolarsResult<LazyFrame> {
    let to = Arc::new(Mutex::new(Some(Writable::Local(to))));
    let target = SinkTarget::Dyn(SpecialEq::new(to));
    plan.sink(
        SinkDestination::File { target },
        format.clone(),
        UnifiedSinkArgs::default(),
    )
}

/// Collects `plans` in one call, or again without shared parts if planning panics, and says which.
pub(crate) fn streamed(plans: Vec<LazyFrame>) -> Result<(Vec<DataFrame>, bool), Fault> {
    let plans: Vec<DslPlan> = plans
        .into_iter()
        .map(|plan| plan.logical_plan)
        .collect();
    let all = |flags| {
        caught(|| LazyFrame::collect_all_with_engine(plans.clone(), Engine::Streaming, flags))
    };
    let planning = || {
        caught(|| LazyFrame::explain_all(plans.clone(), OptFlags::default() | OptFlags::STREAMING))
    };
    let (rows, unshared) = match all(OptFlags::default()) {
        Err(_) if planning().is_err() => (
            all(OptFlags::default() & !OptFlags::COMM_SUBPLAN_ELIM)?,
            true,
        ),
        collected => (collected?, false),
    };
    Ok((rows.map_err(polars)?, unshared))
}

/// Makes a fault of an error of Polars, which names no node.
pub(crate) fn polars(error: PolarsError) -> Fault {
    Fault::new(Stage::Run, error.to_string())
}
