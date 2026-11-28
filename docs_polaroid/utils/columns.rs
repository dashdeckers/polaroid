//! Making a test's input columns: Lists of floats or Booleans, nulls, and their dtypes.

use polars::prelude::*;

use crate::Result;

/// Returns a List column of floats named `name`, one row per list.
pub(crate) fn lists(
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
pub(crate) fn nullable<T>(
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
pub(crate) fn list_dtype(inner: DataType) -> DataType {
    DataType::List(Box::new(inner))
}

/// Returns the Array dtype of `inner` with `width` values.
pub(crate) fn array_dtype(
    inner: DataType,
    width: usize,
) -> DataType {
    DataType::Array(Box::new(inner), width)
}

/// Returns the values written in `text`, apart by spaces, such as `1 -0 nan -inf`; `null` is null.
pub(crate) fn parsed(text: &str) -> Result<Vec<Option<f64>>> {
    text.split_whitespace()
        .map(|value| {
            Ok((value != "null")
                .then(|| value.parse())
                .transpose()?)
        })
        .collect()
}
