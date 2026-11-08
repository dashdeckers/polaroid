//! A block whose rows Polars writes, into the file that the caller of `sink` chooses.

use std::path::Path;

use polars::prelude::{LazyFrame, SinkTarget};

use super::{Block, Input};
use crate::fault::Refusal;

/// A block whose rows Polars writes into one file, row by row as they arrive.
pub trait Sink<const N: usize = 1>: Block<N, 1> {
    /// Returns the file it writes.
    fn target(&self) -> &Path;

    /// Returns the plan that writes `input` into `to`.
    fn sink(
        &self,
        input: Input,
        to: SinkTarget,
    ) -> Result<LazyFrame, Refusal>;
}
