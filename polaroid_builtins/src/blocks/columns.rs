//! Blocks that rename, drop or add columns, or drop the rows with a null in some.

use std::collections::BTreeMap;

use polaroid_core::{Block, Input, Refusal};
use polars::prelude::{Expr, IdxSize, LazyFrame, PlSmallStr};
use schemars::JsonSchema;
use serde::Deserialize;

use super::selectors::selector;

/// Renames each column that is a key of `mapping` to its value, all at once.
#[derive(Deserialize, JsonSchema)]
pub struct Rename {
    /// The new name of each column, by its old name.
    #[schemars(extend("x-form" = { "reads": "frame" }))]
    pub mapping: BTreeMap<String, String>,
    /// Refuses a name the frame lacks, on if left out; off, such a name is passed over.
    #[serde(default = "strict")]
    pub strict: bool,
}

/// Removes the columns of `columns`.
#[derive(Deserialize, JsonSchema)]
pub struct Drop {
    /// The columns to remove, each a column or a selector.
    pub columns: Vec<Expr>,
    /// Refuses a name the frame lacks, on if left out; off, such a name is passed over.
    #[serde(default = "strict")]
    pub strict: bool,
}

/// Drops each row with a null in a column of `subset`; the rows left keep their order.
#[derive(Deserialize, JsonSchema)]
pub struct DropNulls {
    /// The columns to look in, each a column or a selector; every column if left out.
    #[serde(default)]
    pub subset: Option<Vec<Expr>>,
}

/// Adds a first column that numbers the rows.
#[derive(Deserialize, JsonSchema)]
pub struct WithRowIndex {
    /// The name of the new column, `index` if left out.
    #[serde(default = "index")]
    pub name: PlSmallStr,
    /// The number of the first row, 0 if left out.
    #[serde(default)]
    pub offset: IdxSize,
}

/// Returns true: a name the frame lacks is refused unless the file says otherwise, as in Python.
fn strict() -> bool {
    true
}

/// Returns `index`, Python's name for a row index.
fn index() -> PlSmallStr {
    PlSmallStr::from_static("index")
}

impl Block for Rename {
    const INPUTS: [&'static str; 1] = ["frame"];
    const OUTPUTS: [&'static str; 1] = ["frame"];

    fn plan(
        &self,
        [input]: [Input; 1],
    ) -> Result<[LazyFrame; 1], Refusal> {
        Ok([input.frame.rename(
            self.mapping.keys(),
            self.mapping
                .values(),
            self.strict,
        )])
    }
}

impl Block for Drop {
    const INPUTS: [&'static str; 1] = ["frame"];
    const OUTPUTS: [&'static str; 1] = ["frame"];

    fn plan(
        &self,
        [input]: [Input; 1],
    ) -> Result<[LazyFrame; 1], Refusal> {
        let columns = selector(&self.columns, self.strict, "/columns")?;
        Ok([input
            .frame
            .drop(columns)])
    }
}

impl Block for DropNulls {
    const INPUTS: [&'static str; 1] = ["frame"];
    const OUTPUTS: [&'static str; 1] = ["frame"];

    fn plan(
        &self,
        [input]: [Input; 1],
    ) -> Result<[LazyFrame; 1], Refusal> {
        let subset = self
            .subset
            .as_deref()
            .map(|subset| selector(subset, true, "/subset"))
            .transpose()?;
        Ok([input
            .frame
            .drop_nulls(subset)])
    }
}

impl Block for WithRowIndex {
    const INPUTS: [&'static str; 1] = ["frame"];
    const OUTPUTS: [&'static str; 1] = ["frame"];

    fn plan(
        &self,
        [input]: [Input; 1],
    ) -> Result<[LazyFrame; 1], Refusal> {
        Ok([input
            .frame
            .with_row_index(self.name.clone(), Some(self.offset))])
    }
}
