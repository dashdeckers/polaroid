//! The output of a kernel that computes lists row by row, cast once to the dtype it planned.

use polars::chunked_array::builder::get_list_builder;
use polars::prelude::{DataType, IntoSeries, ListBuilderTrait, PlSmallStr, PolarsResult, Series};

/// Returns a column of the rows' lists, f64 or Boolean, None as a null row, cast once to `dtype`.
pub(crate) fn lists(
    rows: impl Iterator<Item = PolarsResult<Option<Series>>>,
    dtype: &DataType,
) -> PolarsResult<Series> {
    let computed = match dtype.inner_dtype() {
        Some(DataType::Boolean) => DataType::Boolean,
        _ => DataType::Float64,
    };
    let mut lists = get_list_builder(&computed, 0, rows.size_hint().0, PlSmallStr::EMPTY);
    for row in rows {
        lists.append_opt_series(row?.as_ref())?;
    }
    lists
        .finish()
        .into_series()
        .cast(dtype)
}
