//! The output column of a kernel, made from the values it computed row by row in f64.

use polars::prelude::{DataType, Float64Chunked, IntoSeries, PolarsResult, Series};

/// Returns the values computed in f64 as a column, rounded once to `dtype`.
pub(crate) fn floats(
    values: Float64Chunked,
    dtype: &DataType,
) -> PolarsResult<Series> {
    values
        .into_series()
        .cast(dtype)
}
