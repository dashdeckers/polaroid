//! A channel's value in one figure: a number, a text, or a list of values, read from a column.

use polars::prelude::{Column, DataType, PolarsResult, Series};

/// A channel's value in one figure; a null number is NaN, a null text is `null`.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Value {
    Number(f64),
    Text(String),
    List(Vec<Value>),
}

impl Value {
    /// Reads the value of row `row` of `column`; a null list is an empty one.
    pub(crate) fn of(
        column: &Column,
        row: usize,
    ) -> PolarsResult<Value> {
        let start = i64::try_from(row).unwrap_or(i64::MAX);
        let one = column
            .as_materialized_series()
            .slice(start, 1);
        Ok(values(&one)?
            .into_iter()
            .next()
            .unwrap_or(Value::List(Vec::new())))
    }

    /// Reads the value of every row of `column`.
    pub(crate) fn all(column: &Column) -> PolarsResult<Vec<Value>> {
        values(column.as_materialized_series())
    }

    /// Returns the value at `path`, the outer place first; a value less deep repeats below it.
    pub(crate) fn at(
        &self,
        path: &[usize],
    ) -> Option<&Value> {
        match (self, path.split_first()) {
            (Value::List(items), Some((place, rest))) => items
                .get(*place)?
                .at(rest),
            (value, _) => Some(value),
        }
    }

    /// Returns every value inside its lists, in reading order.
    pub(crate) fn leaves(&self) -> Box<dyn Iterator<Item = &Value> + '_> {
        match self {
            Value::List(items) => Box::new(
                items
                    .iter()
                    .flat_map(Value::leaves),
            ),
            leaf => Box::new(std::iter::once(leaf)),
        }
    }

    /// Returns the number, NaN for a value that is none.
    pub(crate) fn number(&self) -> f64 {
        match self {
            Value::Number(number) => *number,
            Value::Text(_) | Value::List(_) => f64::NAN,
        }
    }

    /// Returns the value as text, as a tip or a key writes it.
    pub(crate) fn text(&self) -> String {
        match self {
            Value::Number(number) => number.to_string(),
            Value::Text(text) => text.clone(),
            Value::List(_) => String::new(),
        }
    }

    /// Returns the lengths of its lists `depth` levels down, the outer first, in reading order.
    pub(crate) fn outline(
        &self,
        depth: usize,
    ) -> Vec<usize> {
        match (self, depth) {
            (Value::List(items), 1..) => std::iter::once(items.len())
                .chain(
                    items
                        .iter()
                        .flat_map(|item| item.outline(depth - 1)),
                )
                .collect(),
            _ => Vec::new(),
        }
    }

    /// Returns the path of each value `depth` levels down, in reading order.
    pub(crate) fn paths(
        &self,
        depth: usize,
    ) -> Vec<[usize; 2]> {
        match (self, depth) {
            (Value::List(items), 1) => (0..items.len())
                .map(|place| [place, 0])
                .collect(),
            (Value::List(items), 2..) => items
                .iter()
                .enumerate()
                .flat_map(|(outer, item)| {
                    item.paths(1)
                        .into_iter()
                        .map(move |[inner, _]| [outer, inner])
                })
                .collect(),
            _ => vec![[0, 0]],
        }
    }
}

/// Returns the values of `series`: numbers as numbers, lists as lists, anything else as text.
fn values(series: &Series) -> PolarsResult<Vec<Value>> {
    match series.dtype() {
        DataType::List(_) => {
            let lists = series.list()?;
            (0..lists.len())
                .map(|i| {
                    let items = match lists.get_as_series(i) {
                        Some(items) => values(&items)?,
                        None => Vec::new(),
                    };
                    Ok(Value::List(items))
                })
                .collect()
        }
        DataType::Array(inner, _) => values(&series.cast(&DataType::List(inner.clone()))?),
        dtype if dtype.is_primitive_numeric() => Ok(series
            .cast(&DataType::Float64)?
            .f64()?
            .iter()
            .map(|number| Value::Number(number.unwrap_or(f64::NAN)))
            .collect()),
        _ => Ok(series
            .cast(&DataType::String)?
            .str()?
            .iter()
            .map(|text| {
                Value::Text(
                    text.unwrap_or("null")
                        .to_owned(),
                )
            })
            .collect()),
    }
}
