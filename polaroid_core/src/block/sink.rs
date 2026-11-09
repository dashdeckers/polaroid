//! A block whose rows Polars writes, in the format it names, into a file the runner opens.

use std::path::Path;

use polars::prelude::FileWriteFormat;

use super::Block;

/// A block whose rows Polars writes into one file, row by row as they arrive.
pub trait Sink<const N: usize = 1>: Block<N, 1> {
    /// Returns the file it writes.
    fn target(&self) -> &Path;

    /// Returns the format Polars writes the file in.
    fn format(&self) -> FileWriteFormat;
}
