//! A kernel's call checked against the type its `dtype` returns for the same input columns.

use polars::prelude::{DataType, PolarsResult, Series, polars_ensure};

use crate::kernel::Kernel;

/// Returns the output of `kernel` on `inputs`, or an error if its type is not what `dtype` says.
pub(crate) fn promised<K: Kernel>(
    kernel: &K,
    inputs: &[Series],
) -> PolarsResult<Series> {
    let dtypes = inputs
        .iter()
        .map(|input| input.dtype())
        .cloned()
        .collect::<Vec<DataType>>();
    let dtype = kernel.dtype(&dtypes)?;
    let column = kernel.call(inputs, &dtype)?;
    polars_ensure!(
        column.dtype() == &dtype,
        ComputeError: "{} returned {} where its field says {}",
        K::NAME,
        column.dtype(),
        dtype
    );
    Ok(column)
}
