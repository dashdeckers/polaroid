//! The crate's one error: the field of the spec it is about, and why.

use polars::prelude::PolarsError;

/// An error: the JSON pointer of the field of the spec it is about, such as `/layers/0/x`, and why.
#[derive(Clone, Debug, PartialEq, thiserror::Error)]
#[error("{why}")]
pub struct Error {
    pub at: Option<String>,
    pub why: String,
}

impl Error {
    /// Makes an error about the field at the pointer `at`.
    pub fn at(
        at: &str,
        why: impl Into<String>,
    ) -> Error {
        Error {
            at: Some(at.to_owned()),
            why: why.into(),
        }
    }

    /// Makes an error about no single field.
    pub fn of(why: impl Into<String>) -> Error {
        Error {
            at: None,
            why: why.into(),
        }
    }
}

impl From<PolarsError> for Error {
    /// Makes an error about no single field, with Polars' message as the reason.
    fn from(error: PolarsError) -> Error {
        Error::of(error.to_string())
    }
}
