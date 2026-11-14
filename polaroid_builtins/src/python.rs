//! Python's defaults and characters of the Polars options types the built-ins take.

use polars::prelude::{
    AsOfOptions,
    CsvParseOptions,
    CsvWriterOptions,
    DistinctOptionsDSL,
    HConcatOptions,
    HiveOptions,
    JoinArgs,
    JoinType,
    ParquetOptions,
    ParquetWriteOptions,
    SortMultipleOptions,
    UnionArgs,
};
use serde::Serialize;
use serde::de::DeserializeOwned;

/// A Polars options type as Python's Polars takes it: Rust's own unless an impl says otherwise.
pub trait Python: Default + Serialize + DeserializeOwned {
    /// Returns the options Python's Polars uses when a call leaves them out.
    fn python() -> Self {
        Self::default()
    }

    /// Returns the options once for each enum variant inside them that has defaults of its own.
    fn variants() -> Vec<Self> {
        Vec::new()
    }

    /// Returns the places of the fields that Polars keeps as a byte and Python as a character.
    fn characters() -> &'static [&'static str] {
        &[]
    }

    /// Returns the places among `characters` where Polars reads `null` too.
    fn nulls() -> &'static [&'static str] {
        &[]
    }
}

impl Python for UnionArgs {}

impl Python for HConcatOptions {}

impl Python for SortMultipleOptions {}

impl Python for DistinctOptionsDSL {}

impl Python for CsvWriterOptions {
    /// Returns the separator and the quote, which Python writes as `";"` where Polars keeps 59.
    fn characters() -> &'static [&'static str] {
        &[
            "/serialize_options/separator",
            "/serialize_options/quote_char",
        ]
    }
}

impl Python for ParquetWriteOptions {}

impl Python for CsvParseOptions {
    /// Returns the separator, the quote, the end of a line, and a comment's single character.
    fn characters() -> &'static [&'static str] {
        &[
            "/separator",
            "/quote_char",
            "/eol_char",
            "/comment_prefix/Single",
        ]
    }

    /// Returns the quote, which `null` turns off, as Python's `quote_char=None`.
    fn nulls() -> &'static [&'static str] {
        &["/quote_char"]
    }
}

impl Python for ParquetOptions {}

impl Python for HiveOptions {
    /// Returns hive on for a directory alone, as Python's `hive_partitioning=None`; Rust's is on.
    fn python() -> HiveOptions {
        HiveOptions {
            enabled: None,
            ..HiveOptions::default()
        }
    }
}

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
        vec![JoinArgs {
            how: JoinType::AsOf(Box::new(AsOfOptions::python())),
            ..JoinArgs::python()
        }]
    }
}
