//! The rule of the transforms: a null value nulls its row, an empty list is refused, NaN flows on.

use polars::prelude::{
    DataType,
    Float64Chunked,
    IntoSeries,
    PlSmallStr,
    PolarsResult,
    Series,
    polars_ensure,
};

use crate::output::lists;
use crate::rows::{broadcast_len, read, row_at};

/// Runs `row` on each row: a null value nulls the row, and an empty list is refused unless allowed.
pub(crate) fn transform<const N: usize>(
    name: &str,
    inputs: [&Series; N],
    allowed: [bool; N],
    dtype: &DataType,
    mut row: impl FnMut([&[f64]; N]) -> PolarsResult<Vec<f64>>,
) -> PolarsResult<Series> {
    let inputs = inputs
        .into_iter()
        .map(|input| read(input, &DataType::Float64))
        .collect::<PolarsResult<Vec<_>>>()?;
    let lens = inputs
        .iter()
        .map(Vec::len)
        .collect::<Vec<_>>();
    let len = broadcast_len(&lens, name)?;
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
        let values = row(values)?;
        Ok(Some(
            Float64Chunked::from_vec(PlSmallStr::EMPTY, values).into_series(),
        ))
    });
    lists(rows, dtype)
}

/// Returns row `i` of every input as its values in place; None if a row or a value is null.
fn complete<const N: usize>(
    inputs: &[Vec<Option<Series>>],
    i: usize,
) -> Option<[&[f64]; N]> {
    inputs
        .iter()
        .map(|rows| {
            row_at(rows, i)?
                .f64()
                .ok()?
                .cont_slice()
                .ok()
        })
        .collect::<Option<Vec<_>>>()?
        .try_into()
        .ok()
}
