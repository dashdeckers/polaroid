//! A frame written in the pipeline file: its rows, or its columns.

use std::borrow::Cow;
use std::collections::HashSet;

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

/// The refusal of `rows` that are of neither form; it shows both.
const FORMS: &str = "a table is a list of rows, such as `[{\"a\": 1}, {\"a\": 2}]`, or an object \
                     of columns, such as `{\"a\": [1, 2]}`";

/// Returns the columns of `rows` in the order they first appear, null where a row lacks one.
fn turned<'a>(rows: &[&'a Map<String, Value>]) -> Vec<(&'a str, Cow<'a, [Value]>)> {
    let mut seen = HashSet::new();
    rows.iter()
        .flat_map(|row| row.keys())
        .map(String::as_str)
        .filter(|name| seen.insert(*name))
        .map(|name| {
            let values = rows
                .iter()
                .map(|row| {
                    row.get(name)
                        .cloned()
                        .unwrap_or(Value::Null)
                })
                .collect();
            (name, Cow::Owned(values))
        })
        .collect()
}

impl Block<0, 1> for Table {
    const INPUTS: [&'static str; 0] = [];
    const OUTPUTS: [&'static str; 1] = ["frame"];

    /// Refuses `rows` that are neither a list of objects nor an object of lists.
    fn valid(&self) -> Result<(), Refusal> {
        let formed = match &self.rows {
            Value::Object(columns) => columns
                .values()
                .all(Value::is_array),
            Value::Array(rows) => rows
                .iter()
                .all(Value::is_object),
            _ => false,
        };
        match formed {
            true => Ok(()),
            false => Err(Refusal::at("/rows", FORMS)),
        }
    }

    fn plan(
        &self,
        _: [Input; 0],
    ) -> Result<[LazyFrame; 1], Refusal> {
        self.valid()?;
        let columns = match &self.rows {
            Value::Object(columns) => columns
                .iter()
                .filter_map(|(name, values)| Some((name.as_str(), Cow::from(values.as_array()?))))
                .collect(),
            Value::Array(rows) => turned(
                &rows
                    .iter()
                    .filter_map(Value::as_object)
                    .collect::<Vec<_>>(),
            ),
            _ => Vec::new(),
        };
        let columns = columns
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
