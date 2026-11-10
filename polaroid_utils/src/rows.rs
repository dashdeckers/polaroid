//! The rows of one input as plain values, with its null rows, inner nulls and empty lists kept.

use polars::prelude::{DataType, PolarsResult, Series, polars_ensure};

use crate::container::{as_list, require_float_inner};

/// One input's rows, each a list of values that may be null, or None for a null row.
pub(crate) struct Rows<T> {
    rows: Vec<Option<Vec<Option<T>>>>,
    inner: DataType,
}

impl Rows<f64> {
    /// Reads a List or Array column of floats as f64, keeping its inner dtype to round back to.
    pub(crate) fn floats(
        column: &Series,
        label: &str,
    ) -> PolarsResult<Self> {
        let (_, inner) = require_float_inner(column.dtype(), label)?;
        let lists = as_list(column)?.cast(&DataType::List(Box::new(DataType::Float64)))?;
        let rows = lists
            .list()?
            .series_iter()
            .map(|row| {
                row.map(|row| {
                    row.f64()
                        .map(|values| {
                            values
                                .iter()
                                .collect()
                        })
                })
                .transpose()
            })
            .collect::<PolarsResult<_>>()?;
        Ok(Self { rows, inner })
    }
}

impl<T> Rows<T> {
    /// Returns the number of rows, before a literal of one row is broadcast.
    pub(crate) fn len(&self) -> usize {
        self.rows.len()
    }

    /// Returns the inner dtype of the column the rows were read from.
    pub(crate) fn inner(&self) -> &DataType {
        &self.inner
    }

    /// Returns row `i`, or the only row of a literal; None for a null row.
    pub(crate) fn row(
        &self,
        i: usize,
    ) -> Option<&[Option<T>]> {
        let at = if self.rows.len() == 1 { 0 } else { i };
        self.rows
            .get(at)?
            .as_deref()
    }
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
