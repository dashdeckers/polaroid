//! The utils' tests: each one pins a rule of the handbook, and its name says the rule.

mod agg_lists;
mod agg_slices;
mod apply_butterworth;
mod apply_fft;
mod apply_interp;
mod cum_agg_runs;
mod range;
mod statistic;
mod transform;
mod zip_binary;

use std::error::Error;
use std::sync::Arc;

use polaroid_utils::{Kernel, Kind};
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

/// Returns the kernel of `kwargs`, written as Python sends them.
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

/// Returns a List column of floats named `name`, one row per list.
fn lists(
    name: &str,
    rows: &[&[f64]],
) -> Series {
    let rows = rows
        .iter()
        .map(|row| Series::new(PlSmallStr::EMPTY, row))
        .collect::<Vec<_>>();
    Series::new(name.into(), rows)
}

/// Returns a List column of floats or Booleans named `name`, where a row or a value may be null.
fn nullable<T>(
    name: &str,
    rows: &[Option<&[Option<T>]>],
) -> Series
where
    Series: for<'a> NamedFrom<&'a [Option<T>], [Option<T>]>,
{
    let rows = rows
        .iter()
        .map(|row| row.map(|row| Series::new(PlSmallStr::EMPTY, row)))
        .collect::<Vec<_>>();
    <Series as NamedFrom<_, [Option<Series>]>>::new(name.into(), rows)
}

/// Returns the List dtype of `inner`.
fn list_dtype(inner: DataType) -> DataType {
    DataType::List(Box::new(inner))
}

/// Returns the Array dtype of `inner` with `width` values.
fn array_dtype(
    inner: DataType,
    width: usize,
) -> DataType {
    DataType::Array(Box::new(inner), width)
}

/// Returns a column as floats, a null as None, so that any dtype of a result compares.
fn floats(column: &Series) -> Result<Vec<Option<f64>>> {
    Ok(column
        .cast(&DataType::Float64)?
        .f64()?
        .iter()
        .collect())
}

/// Returns true if two results are the same, NaN matching NaN and the sign of a zero counting.
fn same(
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

/// Returns the values written in `text`, apart by spaces, such as `1 -0 nan -inf`; `null` is null.
fn parsed(text: &str) -> Result<Vec<Option<f64>>> {
    text.split_whitespace()
        .map(|value| {
            Ok((value != "null")
                .then(|| value.parse())
                .transpose()?)
        })
        .collect()
}

/// Returns true if two lists of results are the same, value for value.
fn agree(
    got: &[Option<f64>],
    expected: &[Option<f64>],
) -> bool {
    got.len() == expected.len()
        && got
            .iter()
            .zip(expected)
            .all(|(got, expected)| same(*got, *expected))
}

/// Returns row `row` of a column of List or Array results, as floats.
fn list_at(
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
fn lists_of(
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
fn values_at(
    column: &Series,
    row: usize,
) -> Result<Vec<f64>> {
    list_at(column, row)?
        .into_iter()
        .collect::<Option<Vec<f64>>>()
        .ok_or_else(|| "the row has a null value".into())
}

/// Returns true if `got` is within `tolerance` of `expected`, relative to it when it is above 1.
fn near(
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
