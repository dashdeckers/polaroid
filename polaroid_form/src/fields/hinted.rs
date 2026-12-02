//! What the marks of a field and the facts of the data make of its control.

use polaroid_core::Pointer;
use polaroid_core::schema::field;
use polars::prelude::{DataType, PlSmallStr};
use serde_json::Value;

use super::Walk;
use crate::choice::text;
use crate::field::{Choice, Control};
use crate::hint::{Column, Hint, Keys};
use crate::number::{Bound, Number};
use crate::schema::drawn;

impl Walk<'_> {
    /// Returns `control` as the marks of its field make it, where the data they ask for is known.
    pub(super) fn hinted(
        &self,
        control: Control,
        schema: &Value,
        hint: &Hint,
        at: &Pointer,
    ) -> Control {
        let is_list = matches!(control, Control::List(_));
        let is_map = matches!(control, Control::Map(_));
        let made = match (&hint.column, &hint.values, &hint.extent, &hint.keys) {
            (Some(column), ..) => self.columns(column, at, is_list),
            (_, Some(from), ..) => self.values(from, is_list),
            (_, _, Some(from), _) => self.ranged(&control, schema, from),
            (.., Some(keys)) if is_map => self.keyed(keys),
            _ => None,
        };
        made.unwrap_or(control)
    }

    /// Returns the input whose columns the field at `at` picks, and the column it holds, if any.
    fn picked(
        &self,
        at: &Pointer,
    ) -> Option<(String, Option<String>)> {
        let site = field(self.defs, self.schema, at)?;
        let column = Hint::of(self.defs, site).column?;
        let held = self
            .value
            .pointer(at.as_str())
            .and_then(Value::as_str);
        Some((column.of, held.map(str::to_owned)))
    }

    /// Returns a pick of columns: greyed where of another kind, or held by a field apart.
    fn columns(
        &self,
        column: &Column,
        at: &Pointer,
        is_list: bool,
    ) -> Option<Control> {
        let fields = drawn(self.defs, self.schema)["properties"].as_object();
        let is_apart = |key: &str, site: &Value| {
            let is_other = Pointer::from("").join(key) != *at;
            is_other
                && column.apart
                && Hint::of(self.defs, site)
                    .column
                    .as_ref()
                    == Some(column)
        };
        let taken: Vec<&str> = fields
            .into_iter()
            .flatten()
            .filter(|(key, site)| is_apart(key, site))
            .filter_map(|(key, _)| self.value[key.as_str()].as_str())
            .collect();
        let offered = |(name, dtype): (&PlSmallStr, &DataType)| Choice {
            value: name.as_str().into(),
            label: name.to_string(),
            help: Some(dtype.to_string()),
            is_greyed: !column.takes(dtype) || taken.contains(&name.as_str()),
        };
        let columns = self
            .facts
            .columns
            .get(&column.of)?;
        Some(pick(
            columns
                .iter()
                .map(offered),
            is_list,
        ))
    }

    /// Returns a pick of the values of the column the field at `from` holds, or that it waits.
    fn values(
        &self,
        from: &Pointer,
        is_list: bool,
    ) -> Option<Control> {
        let (of, column) = self.picked(from)?;
        let Some(column) = column else {
            return Some(Control::Waits(from.clone()));
        };
        let values = self
            .facts
            .values
            .get(&(of, column))?;
        let offered = |value: &Value| Choice {
            value: value.clone(),
            label: text(value),
            help: None,
            is_greyed: false,
        };
        Some(pick(
            values
                .iter()
                .map(offered),
            is_list,
        ))
    }

    /// Returns a number, or a tuple of two, as a slider over the column the field at `from` holds.
    fn ranged(
        &self,
        control: &Control,
        schema: &Value,
        from: &Pointer,
    ) -> Option<Control> {
        let (of, column) = self.picked(from)?;
        let facts = self.facts;
        let is_whole = facts
            .columns
            .get(&of)
            .and_then(|columns| columns.get(column.as_deref()?))
            .is_some_and(DataType::is_integer);
        let (least, most) = *facts
            .extents
            .get(&(of, column?))?;
        let bound = |at| Some(Bound { at, is_out: false });
        // a whole column is slid on whole steps, whatever the field takes
        let over = |number: Number| Number {
            least: bound(least),
            most: bound(most),
            step: number
                .step
                .or(is_whole.then_some(1.0)),
            ..number
        };
        let parts = schema["prefixItems"]
            .as_array()
            .map(Vec::as_slice);
        match (control, parts) {
            (Control::Number(number), _) => Some(Control::Number(over(*number))),
            (_, Some([low, _])) => {
                let number = Number::of(drawn(self.defs, low));
                Some(Control::Pair(over(number), Vec::new()))
            }
            _ => None,
        }
    }

    /// Returns a map with a line for each column of the input its mark names.
    fn keyed(
        &self,
        keys: &Keys,
    ) -> Option<Control> {
        let columns = self
            .facts
            .columns
            .get(&keys.columns)?;
        let names = columns
            .iter_names()
            .map(|name| name.to_string());
        Some(Control::Keyed(names.collect()))
    }
}

/// Returns a pick among `choices`: of several where the field is a list, else of one.
fn pick(
    choices: impl Iterator<Item = Choice>,
    is_list: bool,
) -> Control {
    match is_list {
        true => Control::Ticks(choices.collect()),
        false => Control::Choice(choices.collect()),
    }
}
