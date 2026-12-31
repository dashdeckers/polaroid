//! The trait of a kernel: its name, how Polars may call it, its kwargs, its type, and the call.

use polars::prelude::{DataType, PolarsResult, Series};
use schemars::JsonSchema;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};

/// A kernel's kind: Polars may call it on any part of the rows, or once on all rows of a group.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    Elementwise,
    ReturnsScalar,
}

/// A computation over columns; its fields are the kwargs a caller passes, and they have a schema.
pub trait Kernel: DeserializeOwned + JsonSchema + Send + Sync + 'static {
    /// The kernel's name, which its two symbols carry: `_polars_plugin_<NAME>` and the field's.
    const NAME: &'static str;
    /// The kernel's kind, which the caller passes on to Polars as the plugin's flags.
    const KIND: Kind;
    /// The names of the inputs, in the order they are given.
    const INPUTS: &'static [&'static str];

    /// Returns the output's type from the inputs' types, and refuses at plan time what it can.
    fn dtype(
        &self,
        inputs: &[DataType],
    ) -> PolarsResult<DataType>;

    /// Returns the output column from the input columns, of the type `dtype` returned for theirs.
    fn call(
        &self,
        inputs: &[Series],
        dtype: &DataType,
    ) -> PolarsResult<Series>;
}
