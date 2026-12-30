//! The text of a cell: its value in full, as a table draws it and a copy holds it.

use std::fmt::{self, Debug, Display, Formatter};

use polars::prelude::AnyValue;
use serde_json::Value;

/// A value of a frame that is no null, which is written in full: a list or a struct as JSON.
pub struct Cell<'a>(AnyValue<'a>);

impl<'a> Cell<'a> {
    /// Returns the cell that holds `value`, or none for a null.
    pub fn new(value: AnyValue<'a>) -> Option<Cell<'a>> {
        value
            .null_to_none()
            .map(Cell)
    }
}

impl Display for Cell<'_> {
    fn fmt(
        &self,
        f: &mut Formatter<'_>,
    ) -> fmt::Result {
        match &self.0 {
            // Polars itself shortens these, for a table in a terminal
            AnyValue::Float16(number) => write!(f, "{number}"),
            AnyValue::Float32(number) => write!(f, "{number:?}"),
            AnyValue::Float64(number) => write!(f, "{number:?}"),
            AnyValue::Binary(bytes) => write!(f, "b\"{}\"", bytes.escape_ascii()),
            AnyValue::BinaryOwned(bytes) => write!(f, "b\"{}\"", bytes.escape_ascii()),
            AnyValue::List(_)
            | AnyValue::Array(..)
            | AnyValue::Struct(..)
            | AnyValue::StructOwned(_) => write!(f, "{self:?}"),
            value => f.write_str(&value.str_value()),
        }
    }
}

/// Writes it as JSON, as it stands in a list or a struct: what JSON has no word for, such as a
/// date, as the text of its cell.
impl Debug for Cell<'_> {
    fn fmt(
        &self,
        f: &mut Formatter<'_>,
    ) -> fmt::Result {
        match &self.0 {
            AnyValue::List(items) | AnyValue::Array(items, _) => f
                .debug_list()
                .entries(
                    items
                        .iter()
                        .map(Cell),
                )
                .finish(),
            AnyValue::Struct(..) => {
                let owned = self
                    .0
                    .clone()
                    .into_static();
                write!(f, "{:?}", Cell(owned))
            }
            AnyValue::StructOwned(held) => {
                let (values, fields) = held.as_ref();
                let names = fields
                    .iter()
                    .map(|field| Cell(AnyValue::String(&field.name)));
                let values = values
                    .iter()
                    .map(|value| Cell(value.clone()));
                f.debug_map()
                    .entries(names.zip(values))
                    .finish()
            }
            value => {
                let kind = value.dtype();
                match kind.is_numeric() || kind.is_bool() || kind.is_null() {
                    true => write!(f, "{self}"),
                    false => write!(f, "{}", Value::from(self.to_string())),
                }
            }
        }
    }
}
