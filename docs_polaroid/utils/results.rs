//! Reading a kernel's results as floats, and comparing them value for value.

use polars::prelude::*;

use crate::columns::list_dtype;
use crate::{Result, collected};

/// Returns a column as floats, a null as None, so that any dtype of a result compares.
pub(crate) fn floats(column: &Series) -> Result<Vec<Option<f64>>> {
    Ok(column
        .cast(&DataType::Float64)?
        .f64()?
        .iter()
        .collect())
}

/// Returns row `row` of a column of List or Array results, as floats.
pub(crate) fn list_at(
    column: &Series,
    row: usize,
) -> Result<Vec<Option<f64>>> {
    let lists = column.cast(&list_dtype(DataType::Float64))?;
    let values = lists
        .list()?
        .get_as_series(row)
        .ok_or("the result has no such row")?;
    floats(&values)
}

/// Returns the lists of the column `name` of `plan`, collected by `engine`, one per row.
pub(crate) fn lists_of(
    plan: &LazyFrame,
    engine: Engine,
    name: &str,
) -> Result<Vec<Vec<Option<f64>>>> {
    let rows = collected(plan.clone(), engine)?;
    let column = rows
        .column(name)?
        .as_materialized_series();
    (0..column.len())
        .map(|row| list_at(column, row))
        .collect()
}

/// Returns row `row` of a column of List or Array results as plain floats; a null fails the test.
pub(crate) fn values_at(
    column: &Series,
    row: usize,
) -> Result<Vec<f64>> {
    list_at(column, row)?
        .into_iter()
        .collect::<Option<Vec<f64>>>()
        .ok_or_else(|| "the row has a null value".into())
}

/// Returns true if two results are the same, NaN matching NaN and the sign of a zero counting.
pub(crate) fn same(
    got: Option<f64>,
    expected: Option<f64>,
) -> bool {
    match (got, expected) {
        (Some(got), Some(expected)) => {
            got.to_bits() == expected.to_bits() || (got.is_nan() && expected.is_nan())
        }
        (got, expected) => got == expected,
    }
}

/// Returns true if two lists of results are the same, value for value.
pub(crate) fn agree(
    got: &[Option<f64>],
    expected: &[Option<f64>],
) -> bool {
    got.len() == expected.len()
        && got
            .iter()
            .zip(expected)
            .all(|(got, expected)| same(*got, *expected))
}

/// Returns true if `got` is within `tolerance` of `expected`, relative to it when it is above 1.
pub(crate) fn near(
    got: Option<&f64>,
    expected: f64,
    tolerance: f64,
) -> bool {
    got.is_some_and(|got| {
        (got - expected).abs()
            <= tolerance
                * expected
                    .abs()
                    .max(1.0)
    })
}
