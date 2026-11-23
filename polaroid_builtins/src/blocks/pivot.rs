//! The block that turns the values of one column into columns of their own.

use std::sync::Arc;

use polaroid_core::{Block, Input, Refusal, series};
use polars::datatypes::DataType;
use polars::frame::PivotColumnNaming;
use polars::prelude::{DataFrame, Expr, IntoColumn, LazyFrame, PlSmallStr, Selector, element};
use polars::series::Series;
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
    /// The columns, or selectors, that tell the rows apart; every other column if left out.
    #[serde(default)]
    pub index: Option<Vec<Expr>>,
    /// The columns, or selectors, that fill the new ones; every other column if left out.
    #[serde(default)]
    pub values: Option<Vec<Expr>>,
    /// An expression over `element()` that makes a cell's value; if left out, at most one value.
    #[serde(default)]
    pub aggregate_function: Option<Expr>,
    /// Keeps the rows in the order their index first appears, which is slower; off if left out.
    #[serde(default)]
    pub maintain_order: bool,
    /// The text between a values column's name and a value of `on`; `_` if left out.
    #[serde(default = "underscore")]
    pub separator: PlSmallStr,
    /// Puts the values column's name in each new name; left out, `Auto` does so with several.
    #[serde(default = "auto")]
    pub column_naming: PivotColumnNaming,
}

/// Returns `_`, Python's separator.
fn underscore() -> PlSmallStr {
    PlSmallStr::from_static("_")
}

/// Returns `Auto`, Python's naming.
fn auto() -> PivotColumnNaming {
    PivotColumnNaming::Auto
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
            (None, None) => Err(Refusal::at(
                "/index",
                "a pivot needs `index` or `values`; the one left out is every other column",
            )),
        }
    }
}

impl Block for Pivot {
    const INPUTS: [&'static str; 1] = ["frame"];
    const OUTPUTS: [&'static str; 1] = ["frame"];

    fn valid(&self) -> Result<(), Refusal> {
        self.sides(&Selector::Empty)
            .map(drop)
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
            .map_err(|why| Refusal::at("/on_columns", why.to_string()))?;
        let columns = &input.columns;
        let found = on
            .into_columns(columns, &Default::default())
            .unwrap_or_default();
        let named = match found
            .first()
            .and_then(|name| columns.get(name))
        {
            Some(dtype) => fitted(&self.on_columns, named, dtype)?,
            None => named,
        };
        let named = DataFrame::new_infer_height(vec![named.into_column()])?;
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

/// Returns the kind of a type as a refusal names it: flag, number, text, or else the type itself.
fn kind(dtype: &DataType) -> String {
    match dtype {
        DataType::Boolean => "flag".into(),
        dtype if dtype.is_string() || dtype.is_categorical() || dtype.is_enum() => "text".into(),
        dtype if dtype.is_numeric() => "number".into(),
        dtype => dtype.to_string(),
    }
}

/// Refuses values of another kind than `on`, but whole numbers over a time; casts numbers to match.
fn fitted(
    on_columns: &[Value],
    named: Series,
    on: &DataType,
) -> Result<Series, Refusal> {
    let values = named.dtype();
    let (of_values, of_on) = (kind(values), kind(on));
    let other = of_values != of_on && !(values.is_integer() && on.is_temporal());
    let first = on_columns
        .iter()
        .enumerate()
        .find(|(_, value)| value.is_f64() || !(value.is_null() || values.is_float()));
    match first {
        Some((place, value)) if other => {
            let why = format!(
                "`{value}` is a {of_values} and `on` is a {of_on} column: a value must be of \
                 `on`'s kind, or a whole number over a date or a time"
            );
            Err(Refusal::at(&format!("/on_columns/{place}"), why))
        }
        _ if values.is_float() && on.is_float() => Ok(named.cast(on)?),
        _ if values.is_integer() && on.is_integer() => Ok(named.cast(&DataType::Int128)?),
        _ => Ok(named),
    }
}
