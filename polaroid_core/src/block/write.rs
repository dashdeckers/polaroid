//! Blocks whose own code writes, once, with all the rows: one file, or many in a directory.

use std::fs::File;
use std::path::Path;

use polars::prelude::DataFrame;

use super::Block;
use crate::fault::Refusal;

/// A block whose own code writes one file, once, with all the rows that `plan` returned.
pub trait Write<const N: usize = 1>: Block<N, 1> {
    /// Returns the file it writes.
    fn target(&self) -> &Path;

    /// Writes the rows into `to`, the file opened for it; called once, with all of them.
    fn write(
        &self,
        rows: DataFrame,
        to: File,
    ) -> Result<(), Refusal>;
}

/// A block whose own code writes many files into a directory of its own, once, with all the rows.
pub trait WriteFiles<const N: usize = 1>: Block<N, 1> {
    /// Returns the directory it writes, which a run replaces whole.
    fn target(&self) -> &Path;

    /// Writes the rows into files it creates in `to`; called once, with all of them.
    fn write(
        &self,
        rows: DataFrame,
        to: &dyn Directory,
    ) -> Result<(), Refusal>;
}

/// The directory a `WriteFiles` writes into, made by the runner; the block never learns its path.
pub trait Directory {
    /// Creates the file `name`, a relative path inside the directory, and returns it open.
    fn create(
        &self,
        name: &Path,
    ) -> Result<File, Refusal>;
}
