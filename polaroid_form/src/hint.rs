//! What a block's schema marks under `x-form`, and what a form is told about data.

use std::collections::HashMap;

use polaroid_core::Pointer;
use polars::prelude::{DataType, Schema};
use serde::Deserialize;
use serde_json::Value;

use crate::field::Look;
use crate::schema::keyword;

/// What a form is told about data: the columns of each input, and what a run told of a column.
#[derive(Clone, Debug, Default)]
pub struct Facts {
    /// The columns of each input, by the input's name.
    pub columns: HashMap<String, Schema>,
    /// The values a column holds, by its input and its name.
    pub values: HashMap<(String, String), Vec<Value>>,
    /// The least and the most a column holds, by its input and its name.
    pub extents: HashMap<(String, String), (f64, f64)>,
}

/// The marks of a field under `x-form`; a mark the walk does not know is passed over.
#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub(crate) struct Hint {
    pub(crate) column: Option<Column>,
    /// The field that picks the column whose values this one offers.
    pub(crate) values: Option<Pointer>,
    /// The field that picks the column whose least and most bound this one.
    pub(crate) extent: Option<Pointer>,
    pub(crate) keys: Option<Keys>,
    /// The parts of it that its block takes no value for.
    pub(crate) refused: Vec<String>,
    #[serde(flatten)]
    pub(crate) look: Look,
}

/// A pick of the columns of the input `of`, of one kind, apart from the fields of the same mark.
#[derive(Debug, PartialEq, Deserialize)]
pub(crate) struct Column {
    pub(crate) of: String,
    #[serde(default)]
    kind: String,
    #[serde(default)]
    pub(crate) apart: bool,
}

/// A map with a line for each column of the input `columns`.
#[derive(Debug, Deserialize)]
pub(crate) struct Keys {
    pub(crate) columns: String,
}

impl Hint {
    /// Returns the marks of `schema`, or none where they do not read.
    pub(crate) fn of(
        defs: &Value,
        schema: &Value,
    ) -> Hint {
        keyword(defs, schema, "x-form")
            .and_then(|marks| Hint::deserialize(marks).ok())
            .unwrap_or_default()
    }
}

impl Column {
    /// Checks whether a column of the type `dtype` is of the kind the mark asks for.
    pub(crate) fn takes(
        &self,
        dtype: &DataType,
    ) -> bool {
        match self.kind.as_str() {
            "number" => dtype.is_numeric(),
            "text" => dtype.is_string() || dtype.is_categorical() || dtype.is_enum(),
            "time" => dtype.is_temporal(),
            "flag" => dtype.is_bool(),
            "list" => dtype.is_list() || dtype.is_array(),
            _ => true,
        }
    }
}
