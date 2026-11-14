//! The block that turns the values of one column into columns of their own.

use std::sync::Arc;

use polaroid_core::{Block, Input, Refusal, series};
use polars::frame::PivotColumnNaming;
use polars::prelude::{DataFrame, Expr, IntoColumn, LazyFrame, PlSmallStr, Selector, element};
use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::Value;

use super::selectors::selector;

/// Makes a column of each value of `on_columns`, filled from `values`, with a row per `index`.
#[derive(Deserialize, JsonSchema)]
pub struct Pivot {
    /// The column whose values name the new columns.
    pub on: Expr,
    /// The values of `on` to make columns of, in this order, as plain JSON; others are left out.
    pub on_columns: Vec<Value>,
    /// The columns that tell the rows apart, each a column or a selector; every other if left out.
    #[serde(default)]
    pub index: Option<Vec<Expr>>,
    /// The columns that fill the new ones, each a column or a selector; every other if left out.
    #[serde(default)]
    pub values: Option<Vec<Expr>>,
    /// An expression over `element()` that makes one value of a cell; one value only if left out.
    #[serde(default)]
    pub aggregate_function: Option<Expr>,
    /// Keeps the rows in the order their index first appears, which is slower; off if left out.
    #[serde(default)]
    pub maintain_order: bool,
    /// The text between a values column's name and a value of `on`; `_` if left out.
    #[serde(default = "underscore")]
    pub separator: PlSmallStr,
    /// Puts the values column's name in each new name: `Auto` if left out, with several only.
    #[serde(default = "auto")]
    pub column_naming: PivotColumnNaming,
}

/// Returns `_`, Python's separator.
fn underscore() -> PlSmallStr {
    PlSmallStr::from_static("_")
}

/// Returns Python's naming: the values column's name only when there are several.
fn auto() -> PivotColumnNaming {
    PivotColumnNaming::Auto
}

/// Returns the refusal of a pivot with neither `index` nor `values`, as Python refuses it.
fn neither() -> Refusal {
    Refusal::at(
        "/index",
        "a pivot needs `index` or `values`; the one left out is every other column",
    )
}

impl Pivot {
    /// Returns the selectors of `index` and `values`, the one left out as every other column.
    fn sides(
        &self,
        on: &Selector,
    ) -> Result<(Selector, Selector), Refusal> {
        let index = self
            .index
            .as_deref()
            .map(|index| selector(index, true, "/index"))
            .transpose()?;
        let values = self
            .values
            .as_deref()
            .map(|values| selector(values, true, "/values"))
            .transpose()?;
        let others = |given: &Selector| Selector::Wildcard - on.clone() - given.clone();
        match (index, values) {
            (Some(index), Some(values)) => Ok((index, values)),
            (Some(index), None) => Ok((index.clone(), others(&index))),
            (None, Some(values)) => Ok((others(&values), values)),
            (None, None) => Err(neither()),
        }
    }
}

impl Block for Pivot {
    const INPUTS: [&'static str; 1] = ["frame"];
    const OUTPUTS: [&'static str; 1] = ["frame"];

    fn valid(&self) -> Result<(), Refusal> {
        match (&self.index, &self.values) {
            (None, None) => Err(neither()),
            _ => Ok(()),
        }
    }

    fn plan(
        &self,
        [input]: [Input; 1],
    ) -> Result<[LazyFrame; 1], Refusal> {
        let on = self
            .on
            .clone()
            .try_into_selector()
            .map_err(|why| Refusal::at("/on", why.to_string()))?;
        let (index, values) = self.sides(&on)?;
        let named = series(PlSmallStr::from_static("on"), &self.on_columns)
            .and_then(|named| DataFrame::new_infer_height(vec![named.into_column()]))
            .map_err(|why| Refusal::at("/on_columns", why.to_string()))?;
        let agg = self
            .aggregate_function
            .clone()
            .unwrap_or_else(|| element().item(true));
        Ok([input.frame.pivot(
            on,
            Arc::new(named),
            index,
            values,
            agg,
            self.maintain_order,
            self.separator
                .clone(),
            self.column_naming,
        )])
    }
}
