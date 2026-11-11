//! The trait of a kernel: its name, how Polars may call it, its output's field, and the call.

use polars::prelude::{Field, PolarsResult, Series};
use serde::de::DeserializeOwned;

/// A kernel's kind: Polars may call it on any part of the rows, or once on all rows of a group.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Elementwise,
    ReturnsScalar,
}

/// A computation over columns; its fields are the kwargs a caller passes.
pub trait Kernel: DeserializeOwned + Send + Sync + 'static {
    /// The kernel's name, which its two symbols carry: `_polars_plugin_<NAME>` and the field's.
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
