//! Python's defaults of the Polars options types the built-ins take, where they are not Rust's.

use polars::prelude::{
    AsOfOptions,
    CsvWriterOptions,
    DistinctOptionsDSL,
    HConcatOptions,
    JoinArgs,
    JoinType,
    ParquetWriteOptions,
    SortMultipleOptions,
    UnionArgs,
};
use serde::Serialize;
use serde::de::DeserializeOwned;

/// A Polars options type with Python's defaults: Rust's own unless an impl sets others.
pub trait Python: Default + Serialize + DeserializeOwned {
    /// Returns the options Python's Polars uses when a call leaves them out.
    fn python() -> Self {
        Self::default()
    }

    /// Returns the options once for each enum variant inside them that has defaults of its own.
    fn variants() -> Vec<Self> {
        Vec::new()
    }
}

impl Python for UnionArgs {}

impl Python for HConcatOptions {}

impl Python for SortMultipleOptions {}

impl Python for DistinctOptionsDSL {}

impl Python for CsvWriterOptions {}

impl Python for ParquetWriteOptions {}

impl Python for AsOfOptions {
    /// Returns the options of Python's `join_asof`: equal keys match, and sortedness is checked.
    fn python() -> AsOfOptions {
        AsOfOptions {
            allow_eq: true,
            check_sortedness: true,
            ..AsOfOptions::default()
        }
    }
}

impl Python for JoinArgs {
    /// Returns an as-of join with Python's as-of defaults, for a file that writes `AsOf` in part.
    fn variants() -> Vec<JoinArgs> {
        vec![JoinArgs::new(JoinType::AsOf(
            Box::new(AsOfOptions::python()),
        ))]
    }
}
