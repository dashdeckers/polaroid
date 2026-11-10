//! The output of a kernel that computes lists row by row, cast once to the dtype it planned.

use polars::prelude::{
    DataType,
    Float64Type,
    IntoSeries,
    ListBuilderTrait,
    ListPrimitiveChunkedBuilder,
    PlSmallStr,
    PolarsResult,
    Series,
};

/// Returns a column of the rows' lists, None as a null row, cast once to `dtype`, a List or Array.
pub(crate) fn float_lists(
    rows: impl Iterator<Item = PolarsResult<Option<Vec<f64>>>>,
    dtype: &DataType,
) -> PolarsResult<Series> {
    let mut lists = ListPrimitiveChunkedBuilder::<Float64Type>::new(
        PlSmallStr::EMPTY,
        rows.size_hint().0,
        0,
        DataType::Float64,
    );
    for row in rows {
        match row? {
            Some(values) => lists.append_slice(&values),
            None => lists.append_null(),
        }
    }
    lists
        .finish()
        .into_series()
        .cast(dtype)
}
