//! The values of one figure, read from its row, beside the values kept over the whole frame.

use std::collections::BTreeMap;
use std::sync::Arc;

use polars::prelude::{Column, PlSmallStr, PolarsResult};

use crate::columns::{Channel, Columns};
use crate::value::Value;

/// The values of one figure's columns, and the values or ends kept of each over the whole frame.
pub(crate) struct Row {
    values: BTreeMap<PlSmallStr, Arc<Value>>,
    kept: BTreeMap<(PlSmallStr, bool), Value>,
}

impl Row {
    /// Reads row `row` of the outputs of `columns`, each found by `column`, beside `kept`.
    pub(crate) fn read<'c>(
        columns: &Columns,
        column: impl Fn(&str) -> PolarsResult<&'c Column>,
        row: usize,
        kept: Vec<Value>,
    ) -> PolarsResult<Row> {
        let mut values = BTreeMap::new();
        for name in &columns.outputs {
            values.insert(name.clone(), Arc::new(Value::of(column(name)?, row)?));
        }
        let kept = columns
            .kept
            .iter()
            .map(|kept| (kept.name.clone(), kept.ends))
            .zip(kept)
            .collect();
        Ok(Row { values, kept })
    }

    /// Returns the value of the column of `channel` in this figure.
    pub(crate) fn value(
        &self,
        channel: &Channel,
    ) -> Option<&Arc<Value>> {
        self.values
            .get(&channel.name)
    }

    /// Returns the values of `channel` kept over the frame, as they first come, or its ends:
    /// least, least above 0, greatest.
    pub(crate) fn kept(
        &self,
        channel: &Channel,
        ends: bool,
    ) -> Option<&Value> {
        self.kept
            .get(&(channel.name.clone(), ends))
    }
}
