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

use polaroid_plugin::Kernel;
use polars::prelude::*;
use serde_json::Value;

use crate::shared::queries::{ENGINES, collected, expr};

/// The helpers that the tests of kernel libraries share, read from their own file.
#[path = "../plugin"]
mod shared {
    pub mod queries;
}

/// The result of a test: any error fails it.
type Result<T = ()> = std::result::Result<T, Box<dyn Error>>;

/// The names of the aggregations, as kwargs write them.
const AGGREGATIONS: [&str; 8] = [
    "sum", "mean", "median", "std", "min", "max", "delta", "count",
];

/// Returns the kernel that `kwargs` describe, read from JSON with the names Python sends.
fn kernel<K: Kernel>(kwargs: Value) -> Result<K> {
    Ok(serde_json::from_value(kwargs)?)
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
