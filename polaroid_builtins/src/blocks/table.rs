//! A frame written in the pipeline file: its rows, or its columns.

use polaroid_core::{Block, Input, Refusal, series};
use polars::prelude::{Column, DataFrame, IntoLazy, LazyFrame};
use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::{Map, Value};

/// Makes a frame of the rows written in the file: a list of objects, or an object of lists.
#[derive(Deserialize, JsonSchema)]
pub struct Table {
    /// The rows as `[{"a": 1}, {"a": 2}]`, or the columns as `{"a": [1, 2]}`.
    pub rows: Value,
}

/// The refusal of `rows` of neither form, which shows both.
const FORMS: &str = "a table is a list of rows, such as `[{\"a\": 1}, {\"a\": 2}]`, or an object \
                     of columns, such as `{\"a\": [1, 2]}`";

impl Table {
    /// Returns each column's name and values, or a refusal at `/rows` of neither form.
    fn columns(&self) -> Result<Vec<(&str, Vec<Value>)>, Refusal> {
        let columns = match &self.rows {
            Value::Object(columns) => columns
                .iter()
                .map(|(name, values)| {
                    Some((
                        name.as_str(),
                        values
                            .as_array()?
                            .clone(),
                    ))
                })
                .collect(),
            Value::Array(rows) => rows
                .iter()
                .map(Value::as_object)
                .collect::<Option<Vec<_>>>()
                .map(|rows| turned(&rows)),
            _ => None,
        };
        columns.ok_or_else(|| Refusal::at("/rows", FORMS))
    }
}

/// Returns the columns of `rows` in the order they first appear, null where a row lacks one.
fn turned<'a>(rows: &[&'a Map<String, Value>]) -> Vec<(&'a str, Vec<Value>)> {
    let mut names: Vec<&str> = Vec::new();
    for name in rows
        .iter()
        .flat_map(|row| row.keys())
    {
        if !names.contains(&name.as_str()) {
            names.push(name);
        }
    }
    names
        .into_iter()
        .map(|name| {
            let values = rows
                .iter()
                .map(|row| {
                    row.get(name)
                        .cloned()
                        .unwrap_or(Value::Null)
                })
                .collect();
            (name, values)
        })
        .collect()
}

impl Block<0, 1> for Table {
    const INPUTS: [&'static str; 0] = [];
    const OUTPUTS: [&'static str; 1] = ["frame"];

    /// Refuses `rows` that are neither a list of objects nor an object of lists.
    fn valid(&self) -> Result<(), Refusal> {
        self.columns()
            .map(drop)
    }

    fn plan(
        &self,
        _: [Input; 0],
    ) -> Result<[LazyFrame; 1], Refusal> {
        let columns = self
            .columns()?
            .into_iter()
            .map(|(name, values)| {
                series(name.into(), &values)
                    .map(Column::from)
                    .map_err(|e| Refusal::at("/rows", format!("`{name}`: {e}")))
            })
            .collect::<Result<Vec<Column>, Refusal>>()?;
        let frame = DataFrame::new_infer_height(columns)
            .map_err(|e| Refusal::at("/rows", e.to_string()))?;
        Ok([frame.lazy()])
    }
}
