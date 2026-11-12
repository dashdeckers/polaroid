//! The block that drops duplicate rows.

use polaroid_core::{Block, Input, Refusal};
use polars::prelude::{DistinctOptionsDSL, LazyFrame};
use schemars::JsonSchema;
use serde::Deserialize;

use super::order::found;
use crate::Filled;

/// Drops duplicate rows: keeps one of each set of rows equal in `subset`, or none, as asked.
#[derive(Deserialize, JsonSchema)]
pub struct Unique {
    /// Polars' options: `subset`, every column if left out; `keep_strategy`; `maintain_order`.
    #[serde(default)]
    pub options: Filled<DistinctOptionsDSL>,
}

impl Block for Unique {
    const INPUTS: [&'static str; 1] = ["frame"];
    const OUTPUTS: [&'static str; 1] = ["frame"];

    fn valid(&self) -> Result<(), Refusal> {
        let Some([]) = self
            .options
            .0
            .subset
            .as_deref()
        else {
            return Ok(());
        };
        let why = "a subset needs at least one entry: leave it out to compare every column";
        Err(Refusal::at("/options/subset", why))
    }

    fn plan(
        &self,
        [input]: [Input; 1],
    ) -> Result<[LazyFrame; 1], Refusal> {
        let DistinctOptionsDSL {
            subset,
            maintain_order,
            keep_strategy,
        } = self
            .options
            .0
            .clone();
        found(
            subset
                .as_deref()
                .unwrap_or_default(),
            &input.columns,
            "/options/subset",
        )?;
        let unique = if maintain_order {
            input
                .frame
                .unique_stable_generic(subset, keep_strategy)
        } else {
            input
                .frame
                .unique_generic(subset, keep_strategy)
        };
        Ok([unique])
    }
}
