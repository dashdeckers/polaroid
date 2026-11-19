//! The rows of the built-in methods, one file for each namespace, in the order they are read.

mod array;
mod binary;
mod boolean;
mod categorical;
mod expr;
mod function;
mod list;
mod ranges;
mod rolling;
mod string;
mod structs;
mod temporal;

use super::derive::Row;

/// Returns every row, in order.
pub(super) fn rows() -> Vec<Row> {
    [
        expr::rows(),
        function::rows(),
        boolean::rows(),
        rolling::rows(),
        ranges::rows(),
        string::rows(),
        temporal::rows(),
        list::rows(),
        array::rows(),
        structs::rows(),
        binary::rows(),
        categorical::rows(),
    ]
    .into_iter()
    .flatten()
    .collect()
}
