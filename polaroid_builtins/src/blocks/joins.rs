//! The join of two frames, with every join Polars has: on equal keys, as-of, semi, anti, cross.

use polaroid_core::{Block, Input, Refusal};
use polars::prelude::{Expr, JoinArgs, JoinType, LazyFrame, PlSmallStr, col};
use polars_plan::utils::expr_to_leaf_column_names;
use schemars::JsonSchema;
use serde::Deserialize;

use super::lengths::rising;
use crate::Filled;

/// Joins the `left` frame to the `right` frame where the keys match, as Polars' `JoinArgs` say.
#[derive(Deserialize, JsonSchema)]
pub struct Join {
    /// The keys of the left frame; none on either side for a cross join.
    #[schemars(extend("x-form" = { "reads": "left" }))]
    pub left_on: Vec<Expr>,
    /// The keys of the right frame, each matched to the key of `left_on` at its place.
    #[schemars(extend("x-form" = { "reads": "right" }))]
    pub right_on: Vec<Expr>,
    /// Polars' options of a join: `how`, `suffix`, `validation`, `coalesce`, `build_side` and more.
    #[serde(default)]
    #[schemars(extend("x-form" = { "refused": ["slice"] }))]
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
        known(&left, &self.left_on, "left")?;
        known(&right, &self.right_on, "right")?;
        let args = self
            .options
            .0
            .clone();
        let (left, right) = match &args.how {
            JoinType::AsOf(asof) if asof.check_sortedness => (
                grouped(left, &self.left_on, &asof.left_by, "left")?,
                grouped(right, &self.right_on, &asof.right_by, "right")?,
            ),
            _ => (left.frame, right.frame),
        };
        Ok([left.join(right, &self.left_on, &self.right_on, args)])
    }
}

/// Refuses the first key of `on` that reads a column the frame on the `name` side lacks.
fn known(
    side: &Input,
    on: &[Expr],
    name: &str,
) -> Result<(), Refusal> {
    let has: Vec<&str> = side
        .columns
        .iter_names()
        .map(PlSmallStr::as_str)
        .collect();
    for (row, key) in on
        .iter()
        .enumerate()
    {
        let reads = expr_to_leaf_column_names(key);
        if let Some(column) = reads
            .iter()
            .find(|column| !has.contains(&column.as_str()))
        {
            let why = format!(
                "the {name} frame has no column `{column}`: it has `{}`",
                has.join("`, `")
            );
            return Err(Refusal::at(&format!("/{name}_on/{row}"), why));
        }
    }
    Ok(())
}

/// Stops the run where the key of one side of an as-of join with groups goes down in a group.
fn grouped(
    side: Input,
    on: &[Expr],
    by: &Option<Vec<PlSmallStr>>,
    name: &str,
) -> Result<LazyFrame, Refusal> {
    let (Some(by @ [_, ..]), [on]) = (by.as_deref(), on) else {
        return Ok(side.frame);
    };
    let Ok(key) = on.to_field(&side.columns) else {
        return Ok(side.frame);
    };
    let groups: Vec<Expr> = by
        .iter()
        .map(|by| col(by.clone()))
        .collect();
    let highest = on
        .clone()
        .cum_max(false)
        .over(groups)?;
    let why = format!(
        "`{}` of the {name} frame goes down here: sort the frame by it before `join`",
        key.name()
    );
    Ok(side
        .frame
        .filter(rising(on.clone(), highest, why)))
}
