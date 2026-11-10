//! The rule of the transforms: a null value nulls its row, an empty list is refused, NaN flows on.

use polars::prelude::{DataType, PolarsResult, Series, polars_ensure};

use crate::output::float_lists;
use crate::rows::{Rows, broadcast_len};

/// Runs `row` on each row: a null value nulls the row, and an empty list is refused unless allowed.
pub(crate) fn transform<const N: usize>(
    name: &str,
    inputs: [Rows<f64>; N],
    allowed: [bool; N],
    dtype: &DataType,
    mut row: impl FnMut([Vec<f64>; N]) -> PolarsResult<Vec<f64>>,
) -> PolarsResult<Series> {
    let len = broadcast_len(
        &inputs
            .each_ref()
            .map(Rows::len),
        name,
    )?;
    let rows = (0..len).map(|i| {
        let Some(values) = complete(&inputs, i) else {
            return Ok(None);
        };
        for (values, allowed) in values
            .iter()
            .zip(allowed)
        {
            polars_ensure!(
                allowed || !values.is_empty(),
                ComputeError:
                "{name}: a row's list is empty; a transform needs at least one \
                sample (pre-filter with list.len() to drop such rows)"
            );
        }
        row(values).map(Some)
    });
    float_lists(rows, dtype)
}

/// Returns row `i` of every input as plain values, or None if a row or a value in it is null.
fn complete<const N: usize>(
    inputs: &[Rows<f64>; N],
    i: usize,
) -> Option<[Vec<f64>; N]> {
    inputs
        .iter()
        .map(|rows| {
            rows.row(i)?
                .iter()
                .copied()
                .collect()
        })
        .collect::<Option<Vec<Vec<f64>>>>()?
        .try_into()
        .ok()
}
