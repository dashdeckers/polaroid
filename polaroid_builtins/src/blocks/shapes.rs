//! Blocks that change the shape of a frame: structs and lists spread out, columns into rows.

use polaroid_core::{Block, Input, Refusal};
use polars::prelude::{
    DataTypeSelector,
    ExplodeOptions,
    Expr,
    LazyFrame,
    PlSmallStr,
    Selector,
    UnpivotArgsDSL,
};
use schemars::JsonSchema;
use serde::de::Error;
use serde::{Deserialize, Deserializer};
use serde_json::Value;

use super::selectors::selector;
use crate::filled::laid;

/// Puts the fields of each struct column in its place, each as a column of its own.
#[derive(Deserialize, JsonSchema)]
pub struct Unnest {
    /// The struct columns, each a column or a selector; every struct column if left out.
    #[serde(default)]
    pub columns: Option<Vec<Expr>>,
    /// Text put between a struct's name and a field's to name a new column; none if left out.
    #[serde(default)]
    pub separator: Option<PlSmallStr>,
}

/// Makes a row of each element of the lists in `columns`, the other columns repeated.
#[derive(Deserialize, JsonSchema)]
pub struct Explode {
    /// The list or array columns, each a column or a selector; several explode together.
    pub columns: Vec<Expr>,
    /// Polars' options, each flag on if left out: an empty list and a null each give a null row.
    #[serde(default = "nulls_kept", deserialize_with = "exploding")]
    pub options: ExplodeOptions,
}

/// Stacks the columns of `on` into rows: their names in one column, their values in another.
#[derive(Deserialize, JsonSchema)]
pub struct Unpivot {
    /// The columns to stack, each a column or a selector; every column not in `index` if left out.
    #[serde(default)]
    pub on: Option<Vec<Expr>>,
    /// The columns kept beside each stacked value, each a column or a selector; none if left out.
    #[serde(default)]
    pub index: Vec<Expr>,
    /// The name of the column of names, `variable` if left out.
    #[serde(default)]
    pub variable_name: Option<PlSmallStr>,
    /// The name of the column of values, `value` if left out.
    #[serde(default)]
    pub value_name: Option<PlSmallStr>,
}

/// Returns the options of Python 1.4x's `explode`: an empty list and a null each give a null row.
fn nulls_kept() -> ExplodeOptions {
    ExplodeOptions {
        empty_as_null: true,
        keep_nulls: true,
    }
}

/// Reads options given in part, each flag left out as `nulls_kept` has it.
fn exploding<'de, D: Deserializer<'de>>(deserializer: D) -> Result<ExplodeOptions, D::Error> {
    let defaults = serde_json::to_value(nulls_kept()).map_err(D::Error::custom)?;
    laid(defaults, Value::deserialize(deserializer)?, &[]).map_err(D::Error::custom)
}

impl Block for Unnest {
    const INPUTS: [&'static str; 1] = ["frame"];
    const OUTPUTS: [&'static str; 1] = ["frame"];

    fn plan(
        &self,
        [input]: [Input; 1],
    ) -> Result<[LazyFrame; 1], Refusal> {
        let columns = match &self.columns {
            Some(columns) => selector(columns, true, "/columns")?,
            None => Selector::ByDType(DataTypeSelector::Struct),
        };
        Ok([input.frame.unnest(
            columns,
            self.separator
                .clone(),
        )])
    }
}

impl Block for Explode {
    const INPUTS: [&'static str; 1] = ["frame"];
    const OUTPUTS: [&'static str; 1] = ["frame"];

    fn plan(
        &self,
        [input]: [Input; 1],
    ) -> Result<[LazyFrame; 1], Refusal> {
        let columns = selector(&self.columns, true, "/columns")?;
        Ok([input
            .frame
            .explode(columns, self.options)])
    }
}

impl Block for Unpivot {
    const INPUTS: [&'static str; 1] = ["frame"];
    const OUTPUTS: [&'static str; 1] = ["frame"];

    fn valid(&self) -> Result<(), Refusal> {
        let names = self
            .variable_name
            .as_deref()
            .unwrap_or("variable");
        if names
            != self
                .value_name
                .as_deref()
                .unwrap_or("value")
        {
            return Ok(());
        }
        // the one that is given, as the other may be left out
        let at = match self.value_name {
            Some(_) => "/value_name",
            None => "/variable_name",
        };
        let why = "the column of names and the column of values need two names";
        Err(Refusal::at(at, why))
    }

    fn plan(
        &self,
        [input]: [Input; 1],
    ) -> Result<[LazyFrame; 1], Refusal> {
        let on = self
            .on
            .as_deref()
            .map(|on| selector(on, true, "/on"))
            .transpose()?;
        let args = UnpivotArgsDSL {
            on,
            index: selector(&self.index, true, "/index")?,
            variable_name: self
                .variable_name
                .clone(),
            value_name: self
                .value_name
                .clone(),
        };
        Ok([input
            .frame
            .unpivot(args)])
    }
}
