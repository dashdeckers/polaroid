//! Blocks of one frame whose args are lists of Polars expressions.

use polaroid_core::{Block, Input, Refusal};
use polars::prelude::{Expr, LazyFrame, all_horizontal};
use schemars::JsonSchema;
use serde::Deserialize;

/// Adds a column for each expression; one with the name of a column already there replaces it.
#[derive(Deserialize, JsonSchema)]
pub struct WithColumns {
    /// The columns to add, each named after the first column it reads, or as its alias says.
    pub exprs: Vec<Expr>,
}

/// Keeps only the columns of its expressions, in their order.
#[derive(Deserialize, JsonSchema)]
pub struct Select {
    /// The columns to keep or make, each named after the first column it reads, or its alias.
    pub exprs: Vec<Expr>,
}

/// Keeps the rows where every predicate is true, each over the whole frame; none keeps every row.
#[derive(Deserialize, JsonSchema)]
pub struct Filter {
    /// Expressions that are true or false for each row; a row where one is null is dropped.
    pub predicates: Vec<Expr>,
}

/// Groups the rows by `by` and computes `aggs` for each group: one row per group.
#[derive(Deserialize, JsonSchema)]
pub struct GroupBy {
    /// The keys: rows with the same values in all of them are a group; with none, all rows are.
    pub by: Vec<Expr>,
    /// A column each, such as a sum; one that does not aggregate makes a list of the values.
    pub aggs: Vec<Expr>,
    /// Keeps the groups in the order they first appear, which is slower.
    #[serde(default)]
    pub maintain_order: bool,
}

impl Block for WithColumns {
    const INPUTS: [&'static str; 1] = ["frame"];
    const OUTPUTS: [&'static str; 1] = ["frame"];

    fn plan(
        &self,
        [input]: [Input; 1],
    ) -> Result<[LazyFrame; 1], Refusal> {
        Ok([input
            .frame
            .with_columns(&self.exprs)])
    }
}

impl Block for Select {
    const INPUTS: [&'static str; 1] = ["frame"];
    const OUTPUTS: [&'static str; 1] = ["frame"];

    fn plan(
        &self,
        [input]: [Input; 1],
    ) -> Result<[LazyFrame; 1], Refusal> {
        Ok([input
            .frame
            .select(&self.exprs)])
    }
}

impl Block for Filter {
    const INPUTS: [&'static str; 1] = ["frame"];
    const OUTPUTS: [&'static str; 1] = ["frame"];

    fn plan(
        &self,
        [input]: [Input; 1],
    ) -> Result<[LazyFrame; 1], Refusal> {
        if self
            .predicates
            .is_empty()
        {
            return Ok([input.frame]);
        }
        Ok([input
            .frame
            .filter(all_horizontal(&self.predicates)?)])
    }
}

impl Block for GroupBy {
    const INPUTS: [&'static str; 1] = ["frame"];
    const OUTPUTS: [&'static str; 1] = ["frame"];

    fn plan(
        &self,
        [input]: [Input; 1],
    ) -> Result<[LazyFrame; 1], Refusal> {
        let groups = if self.maintain_order {
            input
                .frame
                .group_by_stable(&self.by)
        } else {
            input
                .frame
                .group_by(&self.by)
        };
        Ok([groups.agg(&self.aggs)])
    }
}
