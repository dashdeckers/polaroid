//! The rows of the built-in methods, one file for each namespace, in the order they are read.

mod function;
mod list;

use super::derive::Row;

/// Returns every row, in order.
pub(super) fn rows() -> Vec<Row> {
    [function::rows(), list::rows()]
        .into_iter()
        .flatten()
        .collect()
}
