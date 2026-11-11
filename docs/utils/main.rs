//! The utils' tests: each one pins a rule of the handbook, and its name says the rule.

mod agg_lists;
mod agg_slices;
mod apply_butterworth;
mod apply_fft;
mod apply_interp;
mod columns;
mod cum_agg_runs;
mod plugin;
mod range;
mod results;
mod statistic;
mod transform;
mod zip_binary;

use std::error::Error;
use std::sync::Arc;

use polaroid_plugin::{Kernel, Kind};
use polars::prelude::*;
use serde_json::Value;

/// The result of a test: any error fails it.
type Result<T = ()> = std::result::Result<T, Box<dyn Error>>;

/// The two engines of Polars, in which every query runs.
const ENGINES: [Engine; 2] = [
    Engine::InMemory,
    Engine::Streaming,
];

/// The names of the aggregations, as kwargs write them.
const AGGREGATIONS: [&str; 8] = [
    "sum", "mean", "median", "std", "min", "max", "delta", "count",
];

/// Returns the kernel that `kwargs` describe, read from JSON with the names Python sends.
fn kernel<K: Kernel>(kwargs: Value) -> Result<K> {
    Ok(serde_json::from_value(kwargs)?)
}

/// Returns an expression that runs `kernel` on `inputs` in a query, as Polars runs its plugin.
fn expr<K: Kernel>(
    kernel: K,
    inputs: &[Expr],
) -> Expr {
    let kernel = Arc::new(kernel);
    let typed = Arc::clone(&kernel);
    let field = move |_: &Schema, fields: &[Field]| typed.field(fields);
    let call = move |columns: &mut [Column]| {
        let series = columns
            .iter()
            .map(|column| {
                column
                    .as_materialized_series()
                    .clone()
            })
            .collect::<Vec<_>>();
        kernel
            .call(&series)
            .map(Column::from)
    };
    match K::KIND {
        Kind::Elementwise => map_multiple(call, inputs, field),
        Kind::ReturnsScalar => apply_multiple(call, inputs, field, true),
    }
}

/// Returns the rows of `plan`, collected by `engine`.
fn collected(
    plan: LazyFrame,
    engine: Engine,
) -> Result<DataFrame> {
    let plans = vec![plan.logical_plan];
    let mut frames = LazyFrame::collect_all_with_engine(plans, engine, OptFlags::default())?;
    frames
        .pop()
        .ok_or_else(|| "the plan gave no frame".into())
}

/// Returns why `result` failed, or None if it did not.
fn refusal<T>(result: PolarsResult<T>) -> Option<String> {
    result
        .err()
        .map(|error| error.to_string())
}

/// Returns why the kernel of `kwargs` refuses inputs of `dtypes` at plan time, or None.
fn refused<K: Kernel>(
    kwargs: Value,
    dtypes: &[DataType],
) -> Result<Option<String>> {
    let fields = dtypes
        .iter()
        .map(|dtype| Field::new("s".into(), dtype.clone()))
        .collect::<Vec<_>>();
    Ok(refusal(kernel::<K>(kwargs)?.field(&fields)))
}
