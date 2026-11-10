//! Blocks that stack two frames: the rows of one under the other's, or the columns beside.

use polaroid_core::{Block, Input, Refusal};
use polars::prelude::{HConcatOptions, LazyFrame, UnionArgs, concat, concat_lf_horizontal};
use schemars::JsonSchema;
use serde::Deserialize;

use crate::Filled;

/// Stacks the rows of the `bottom` frame under those of the `top` frame.
#[derive(Deserialize, JsonSchema)]
pub struct Concat {
    /// Polars' options of a stack: `diagonal` matches columns by name, `to_supertypes` casts.
    #[serde(default)]
    pub options: Filled<UnionArgs>,
}

/// Puts the columns of the `right` frame beside those of the `left` frame, row by row.
#[derive(Deserialize, JsonSchema)]
pub struct ConcatHorizontal {
    /// Polars' options: `strict` refuses frames of two heights, else the shorter gets nulls.
    #[serde(default)]
    pub options: Filled<HConcatOptions>,
}

impl Block<2, 1> for Concat {
    const INPUTS: [&'static str; 2] = ["top", "bottom"];
    const OUTPUTS: [&'static str; 1] = ["frame"];

    fn plan(
        &self,
        [top, bottom]: [Input; 2],
    ) -> Result<[LazyFrame; 1], Refusal> {
        Ok([concat(
            [top.frame, bottom.frame],
            self.options.0,
        )?])
    }
}

impl Block<2, 1> for ConcatHorizontal {
    const INPUTS: [&'static str; 2] = ["left", "right"];
    const OUTPUTS: [&'static str; 1] = ["frame"];

    fn plan(
        &self,
        [left, right]: [Input; 2],
    ) -> Result<[LazyFrame; 1], Refusal> {
        Ok([concat_lf_horizontal(
            [left.frame, right.frame],
            self.options.0,
        )?])
    }
}
