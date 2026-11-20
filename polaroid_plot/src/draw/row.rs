//! The values of one figure, read from its row, beside the keys kept over the whole frame.

use std::collections::BTreeMap;
use std::sync::Arc;

use polars::prelude::{Column, PlSmallStr, PolarsResult};

use crate::shapes::{Shape, Shapes};
use crate::value::Value;

/// The values of one figure's columns, and each key's values or ends over the whole frame.
pub(crate) struct Row {
    columns: BTreeMap<PlSmallStr, Arc<Value>>,
    keys: BTreeMap<(PlSmallStr, bool), Value>,
}

impl Row {
    /// Reads row `row` of the columns of `shapes`, each found by `column`, beside its `keys`.
    pub(crate) fn read<'c>(
        shapes: &Shapes,
        column: impl Fn(&str) -> PolarsResult<&'c Column>,
        row: usize,
        keys: Vec<Value>,
    ) -> PolarsResult<Row> {
        let mut columns = BTreeMap::new();
        for name in &shapes.columns {
            columns.insert(name.clone(), Arc::new(Value::of(column(name)?, row)?));
        }
        let keys = shapes
            .keys
            .iter()
            .map(|key| (key.name.clone(), key.ends))
            .zip(keys)
            .collect();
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

    /// Returns the key `shape` over the frame: its values as they first come, or its two `ends`.
    pub(crate) fn key(
        &self,
        shape: &Shape,
        ends: bool,
    ) -> Option<&Value> {
        self.keys
            .get(&(shape.name.clone(), ends))
    }
}
