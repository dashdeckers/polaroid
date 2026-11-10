//! The rows of an input read in place as f64, and the rule that broadcasts an input of one row.

use polars::prelude::{DataType, Float64Chunked, PolarsResult, Series, polars_ensure};

use crate::container::as_list;

/// Returns the rows of a List or Array column of floats as f64, each in one chunk; None is null.
pub(crate) fn read(column: &Series) -> PolarsResult<Vec<Option<Series>>> {
    Ok(as_list(column)?
        .cast(&DataType::List(Box::new(DataType::Float64)))?
        .list()?
        .series_iter()
        .collect())
}

/// Returns row `i` of `rows`, or the only row of a literal; None for a null row.
pub(crate) fn row_at(
    rows: &[Option<Series>],
    i: usize,
) -> Option<&Float64Chunked> {
    rows.get(if rows.len() == 1 { 0 } else { i })?
        .as_ref()?
        .f64()
        .ok()
}

/// Returns the number of rows of the output: inputs of one row are literals, the others agree.
pub(crate) fn broadcast_len(
    lens: &[usize],
    name: &str,
) -> PolarsResult<usize> {
    let len = lens
        .iter()
        .copied()
        .filter(|&len| len != 1)
        .max()
        .unwrap_or(1);
    for &l in lens {
        polars_ensure!(
            l == len || l == 1,
            ComputeError: "{name}: all inputs must have length {len} or 1 (got {l})"
        );
    }
    Ok(len)
}
