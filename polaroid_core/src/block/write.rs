//! A block whose own code writes, once, with all the rows.

use std::path::Path;

use polars::prelude::DataFrame;

use super::Block;
use crate::fault::Refusal;

/// A block whose own code writes its file, once, with all the rows that `plan` returned.
pub trait Write<const N: usize = 1>: Block<N, 1> {
    /// Returns the file or the folder it writes.
    fn target(&self) -> &Path;

    /// Writes the rows; called once, after all of them have arrived.
    fn write(
        &self,
        rows: DataFrame,
    ) -> Result<(), Refusal>;
}
