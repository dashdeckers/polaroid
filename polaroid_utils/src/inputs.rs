//! The inputs of a kernel, counted before it reads them.

use polars::prelude::{PolarsResult, polars_err};

/// Returns the `N` inputs of the kernel `name`, or an error that says how many it got.
pub(crate) fn exactly<'a, T, const N: usize>(
    inputs: &'a [T],
    name: &str,
) -> PolarsResult<&'a [T; N]> {
    inputs
        .try_into()
        .map_err(|_| {
            polars_err!(ComputeError: "{name} expects exactly {N} inputs, got {}", inputs.len())
        })
}
