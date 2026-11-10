//! The join of two frames, with every join Polars has: on equal keys, as-of, semi, anti, cross.

use polaroid_core::{Block, Input, Refusal};
use polars::prelude::{Expr, JoinArgs, LazyFrame};
use schemars::JsonSchema;
use serde::Deserialize;

use crate::Filled;

/// Joins the `left` frame to the `right` frame where the keys match, as Polars' `JoinArgs` say.
#[derive(Deserialize, JsonSchema)]
pub struct Join {
    /// The keys of the left frame; none on either side for a cross join.
    pub left_on: Vec<Expr>,
    /// The keys of the right frame, each matched to the key of `left_on` at its place.
    pub right_on: Vec<Expr>,
    /// Polars' options of a join: `how`, `suffix`, `validation`, `coalesce`, `build_side` and more.
    #[serde(default)]
    pub options: Filled<JoinArgs>,
}

impl Block<2, 1> for Join {
    const INPUTS: [&'static str; 2] = ["left", "right"];
    const OUTPUTS: [&'static str; 1] = ["frame"];

    fn valid(&self) -> Result<(), Refusal> {
        if self
            .options
            .0
            .slice
            .is_none()
        {
            return Ok(());
        }
        let why = "a join takes no `slice`: Polars sets it itself";
        Err(Refusal::at("/options/slice", why))
    }

    fn plan(
        &self,
        [left, right]: [Input; 2],
    ) -> Result<[LazyFrame; 1], Refusal> {
        let args = self
            .options
            .0
            .clone();
        Ok([left
            .frame
            .join(right.frame, &self.left_on, &self.right_on, args)])
    }
}
