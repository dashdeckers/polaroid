//! The built-in blocks, one module for each shape of block, and the list of them all.

mod expressions;

use polaroid_core::registry::{Entry, block};

pub use self::expressions::{Filter, GroupBy, Select, WithColumns};

/// Returns the entry of every built-in block, for `Registry::new` beside a program's own.
pub fn blocks() -> Vec<Entry> {
    vec![
        block::<WithColumns, _, _>("with_columns"),
        block::<Select, _, _>("select"),
        block::<Filter, _, _>("filter"),
        block::<GroupBy, _, _>("group_by"),
    ]
}
