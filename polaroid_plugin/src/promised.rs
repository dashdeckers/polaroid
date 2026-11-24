//! A kernel's call checked against the type its `field` returns for the same input columns.

use polars::prelude::{Field, PolarsResult, Series, polars_ensure};

use crate::kernel::Kernel;

/// Returns the output of `kernel` on `inputs`, or an error if its type is not what `field` says.
pub(crate) fn promised<K: Kernel>(
    kernel: &K,
    inputs: &[Series],
) -> PolarsResult<Series> {
    let fields = inputs
        .iter()
        .map(|input| {
            input
                .field()
                .into_owned()
        })
        .collect::<Vec<Field>>();
    let declared = kernel.field(&fields)?;
    let column = kernel.call(inputs)?;
    polars_ensure!(
        column.dtype() == declared.dtype(),
        ComputeError: "{} returned {} where its field says {}",
        K::NAME,
        column.dtype(),
        declared.dtype()
    );
    Ok(column)
}
