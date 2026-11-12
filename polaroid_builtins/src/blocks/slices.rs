//! Blocks that keep a run of rows: the first, the last, or those from an offset on.

use polaroid_core::{Block, Input, Refusal};
use polars::prelude::{IdxSize, LazyFrame};
use schemars::JsonSchema;
use serde::Deserialize;

/// Keeps the first `n` rows.
#[derive(Deserialize, JsonSchema)]
pub struct Limit {
    /// The number of rows to keep, 5 if left out; a frame of fewer rows is kept whole.
    #[serde(default = "five")]
    pub n: IdxSize,
}

/// Keeps the last `n` rows.
#[derive(Deserialize, JsonSchema)]
pub struct Tail {
    /// The number of rows to keep, 5 if left out; a frame of fewer rows is kept whole.
    #[serde(default = "five")]
    pub n: IdxSize,
}

/// Keeps `length` rows from the row at `offset` on.
#[derive(Deserialize, JsonSchema)]
pub struct Slice {
    /// The first row to keep: 0 is the first row, and -1 the last.
    pub offset: i64,
    /// The number of rows to keep; if left out, every row from `offset` on.
    #[serde(default)]
    pub length: Option<IdxSize>,
}

/// Returns 5, the number of rows Python's `head` and `tail` keep when `n` is left out.
fn five() -> IdxSize {
    5
}

impl Block for Limit {
    const INPUTS: [&'static str; 1] = ["frame"];
    const OUTPUTS: [&'static str; 1] = ["frame"];

    fn plan(
        &self,
        [input]: [Input; 1],
    ) -> Result<[LazyFrame; 1], Refusal> {
        Ok([input
            .frame
            .limit(self.n)])
    }
}

impl Block for Tail {
    const INPUTS: [&'static str; 1] = ["frame"];
    const OUTPUTS: [&'static str; 1] = ["frame"];

    fn plan(
        &self,
        [input]: [Input; 1],
    ) -> Result<[LazyFrame; 1], Refusal> {
        Ok([input
            .frame
            .tail(self.n)])
    }
}

impl Block for Slice {
    const INPUTS: [&'static str; 1] = ["frame"];
    const OUTPUTS: [&'static str; 1] = ["frame"];

    fn plan(
        &self,
        [input]: [Input; 1],
    ) -> Result<[LazyFrame; 1], Refusal> {
        let length = self
            .length
            .unwrap_or(IdxSize::MAX);
        Ok([input
            .frame
            .slice(self.offset, length)])
    }
}
