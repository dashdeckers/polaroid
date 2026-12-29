//! Blocks that order the rows, or keep the rows at either end of an order.

use polaroid_core::{Block, Input, Refusal};
use polars::prelude::{Expr, IdxSize, LazyFrame, Schema, SortMultipleOptions};
use schemars::JsonSchema;
use serde::Deserialize;

use crate::Filled;

/// Sorts the rows by the first key of `by`, then by the next among rows equal in it, and so on.
#[derive(Deserialize, JsonSchema)]
pub struct Sort {
    /// The keys, each a column or an expression; with none, the frame is handed on unchanged.
    pub by: Vec<Expr>,
    /// Polars' options: `descending` and `nulls_last`, one for each key or one for all.
    #[serde(default)]
    #[schemars(extend("x-form" = { "refused": ["limit"] }))]
    pub options: Filled<SortMultipleOptions>,
}

/// Keeps the `k` rows that are largest by `by`, largest first, with nulls last.
#[derive(Deserialize, JsonSchema)]
pub struct TopK {
    /// The number of rows to keep; a frame of fewer rows is kept whole, sorted.
    pub k: IdxSize,
    /// The keys, each a column or an expression.
    pub by: Vec<Expr>,
    /// Polars' sort options: `descending` turns a key around; `nulls_last` is always on.
    #[serde(default)]
    #[schemars(extend("x-form" = { "refused": ["limit"] }))]
    pub options: Filled<SortMultipleOptions>,
}

/// Keeps the `k` rows that are smallest by `by`, smallest first, with nulls last.
#[derive(Deserialize, JsonSchema)]
pub struct BottomK {
    /// The number of rows to keep; a frame of fewer rows is kept whole, sorted.
    pub k: IdxSize,
    /// The keys, each a column or an expression.
    pub by: Vec<Expr>,
    /// Polars' sort options: `descending` turns a key around; `nulls_last` is always on.
    #[serde(default)]
    #[schemars(extend("x-form" = { "refused": ["limit"] }))]
    pub options: Filled<SortMultipleOptions>,
}

/// Refuses a `limit`, and several orders beside one selector: Polars would use only the first.
fn sortable(
    by: &[Expr],
    options: &SortMultipleOptions,
) -> Result<(), Refusal> {
    if options
        .limit
        .is_some()
    {
        let why = "the options take no `limit`: Polars may or may not cut the rows to it";
        return Err(Refusal::at("/options/limit", why));
    }
    if !matches!(by, [Expr::Selector(_)]) {
        return Ok(());
    }
    let why = "one selector takes one order for its columns: write them one by one to order each";
    if options
        .descending
        .len()
        > 1
    {
        return Err(Refusal::at("/options/descending", why));
    }
    if options
        .nulls_last
        .len()
        > 1
    {
        return Err(Refusal::at("/options/nulls_last", why));
    }
    Ok(())
}

/// Refuses `exprs` at `at` when they are all selectors and none finds a column of `columns`.
pub(super) fn found(
    exprs: &[Expr],
    columns: &Schema,
    at: &str,
) -> Result<(), Refusal> {
    let none = |expr: &Expr| match expr {
        Expr::Selector(selector) => selector
            .into_columns(columns, &Default::default())
            .is_ok_and(|found| found.is_empty()),
        _ => false,
    };
    if exprs.is_empty()
        || !exprs
            .iter()
            .all(none)
    {
        return Ok(());
    }
    let selectors: Vec<String> = exprs
        .iter()
        .map(Expr::to_string)
        .collect();
    let why = format!("no column is found by {}", selectors.join(", "));
    Err(Refusal::at(at, why))
}

/// Refuses as `sortable` does, and no key: Polars would keep the first `k` rows unsorted.
fn ranked(
    by: &[Expr],
    options: &SortMultipleOptions,
) -> Result<(), Refusal> {
    sortable(by, options)?;
    if !by.is_empty() {
        return Ok(());
    }
    let why = "at least one key is needed: with none, the first `k` rows are kept, as `limit` does";
    Err(Refusal::at("/by", why))
}

impl Block for Sort {
    const INPUTS: [&'static str; 1] = ["frame"];
    const OUTPUTS: [&'static str; 1] = ["frame"];

    fn valid(&self) -> Result<(), Refusal> {
        sortable(&self.by, &self.options.0)
    }

    fn plan(
        &self,
        [input]: [Input; 1],
    ) -> Result<[LazyFrame; 1], Refusal> {
        let options = self
            .options
            .0
            .clone();
        Ok([input
            .frame
            .sort_by_exprs(&self.by, options)])
    }
}

impl Block for TopK {
    const INPUTS: [&'static str; 1] = ["frame"];
    const OUTPUTS: [&'static str; 1] = ["frame"];

    fn valid(&self) -> Result<(), Refusal> {
        ranked(&self.by, &self.options.0)
    }

    fn plan(
        &self,
        [input]: [Input; 1],
    ) -> Result<[LazyFrame; 1], Refusal> {
        found(&self.by, &input.columns, "/by")?;
        let options = self
            .options
            .0
            .clone();
        Ok([input
            .frame
            .top_k(self.k, &self.by, options)])
    }
}

impl Block for BottomK {
    const INPUTS: [&'static str; 1] = ["frame"];
    const OUTPUTS: [&'static str; 1] = ["frame"];

    fn valid(&self) -> Result<(), Refusal> {
        ranked(&self.by, &self.options.0)
    }

    fn plan(
        &self,
        [input]: [Input; 1],
    ) -> Result<[LazyFrame; 1], Refusal> {
        found(&self.by, &input.columns, "/by")?;
        let options = self
            .options
            .0
            .clone();
        Ok([input
            .frame
            .bottom_k(self.k, &self.by, options)])
    }
}
