//! The values of one figure, read from its row, and the values of each key over the whole frame.

use std::collections::{BTreeMap, HashSet};
use std::sync::Arc;

use polars::prelude::{Column, DataFrame, PlSmallStr, PolarsResult};

use crate::shapes::{Shape, Shapes};
use crate::value::Value;

/// The values of one figure's columns, and the values of each key over the whole frame.
pub(crate) struct Row {
    columns: BTreeMap<PlSmallStr, Arc<Value>>,
    keys: BTreeMap<PlSmallStr, Value>,
}

impl Row {
    /// Reads row `row` of the columns of `shapes`, each found by `column`, beside the keys' values.
    pub(crate) fn read<'c>(
        shapes: &Shapes,
        column: impl Fn(&str) -> PolarsResult<&'c Column>,
        row: usize,
        keys: BTreeMap<PlSmallStr, Value>,
    ) -> PolarsResult<Row> {
        let mut columns = BTreeMap::new();
        for name in &shapes.columns {
            columns.insert(name.clone(), Arc::new(Value::of(column(name)?, row)?));
        }
        Ok(Row { columns, keys })
    }

    /// Returns the value of the column of `shape` in this figure.
    pub(crate) fn value(
        &self,
        shape: &Shape,
    ) -> Option<&Arc<Value>> {
        self.columns
            .get(&shape.name)
    }

    /// Returns the values of the key `shape` over the whole frame, in the order they first come.
    pub(crate) fn key(
        &self,
        shape: &Shape,
    ) -> Option<&Value> {
        self.keys
            .get(&shape.name)
    }
}

/// Returns the values of each key of `shapes` over `rows`, each once, in the order they first come.
pub(crate) fn keys(
    shapes: &Shapes,
    rows: &DataFrame,
) -> PolarsResult<BTreeMap<PlSmallStr, Value>> {
    let mut keys = BTreeMap::new();
    for (name, _) in &shapes.keys {
        let mut seen = HashSet::new();
        let values = Value::all(rows.column(name)?)?;
        let once = values
            .iter()
            .flat_map(Value::leaves)
            .filter(|value| seen.insert(value.text()))
            .cloned()
            .collect();
        keys.insert(name.clone(), Value::List(once));
    }
    Ok(keys)
}
