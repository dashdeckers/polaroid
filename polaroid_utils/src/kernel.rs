//! The trait of a kernel: its name, how Polars may call it, its output's field, and the call.

use polars::prelude::{Field, PolarsResult, Series, polars_err};
use serde::de::DeserializeOwned;

/// A kernel's kind: Polars may call it on any part of the rows, or once on all rows of a group.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Elementwise,
    ReturnsScalar,
}

/// A computation over list columns; its fields are the kwargs a caller passes.
pub trait Kernel: DeserializeOwned + Send + Sync + 'static {
    /// The kernel's name, as Polars registers the plugin under it.
    const NAME: &'static str;
    /// The kernel's kind, which the caller passes on to Polars as the plugin's flags.
    const KIND: Kind;

    /// Returns the output's field from the inputs' fields, and refuses at plan time what it can.
    fn field(
        &self,
        fields: &[Field],
    ) -> PolarsResult<Field>;

    /// Returns the output column from the input columns.
    fn call(
        &self,
        inputs: &[Series],
    ) -> PolarsResult<Series>;
}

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
