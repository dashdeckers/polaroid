//! The schema of every block's args, made with one generator so that all share one `$defs`.

use polars::prelude::Expr;
use schemars::generate::SchemaSettings;
use serde_json::Value;

use super::{Entry, Registry};
use crate::schema::json_type;

impl Registry {
    /// Returns the schema of the args of the block `name`.
    pub fn schema(
        &self,
        name: &str,
    ) -> Option<&Value> {
        self.entries
            .get(name)
            .map(|(_, schema)| schema)
    }

    /// Returns the `$defs` that every schema points into, Polars' `Expr` among them.
    pub fn defs(&self) -> &Value {
        &self.defs
    }
}

/// Returns each entry's schema and the shared `$defs`; `Expr` comes first and keeps its names.
pub(super) fn schemas(entries: &[Entry]) -> (Vec<Value>, Value) {
    let mut generator = SchemaSettings::draft2020_12().into_generator();
    generator.subschema_for::<Expr>();
    let schemas = entries
        .iter()
        .map(|entry| (entry.schema)(&mut generator).to_value())
        .collect();
    (schemas, Value::Object(generator.take_definitions(false)))
}

/// Checks whether an object's schema takes keys it does not list: a flattened map or enum.
pub(super) fn flattens(schema: &Value) -> bool {
    let extra = &schema["additionalProperties"];
    let is_open = !(extra.is_null() || *extra == false);
    let is_split = ["oneOf", "anyOf", "allOf"]
        .iter()
        .any(|key| {
            schema
                .get(key)
                .is_some()
        });
    is_open || (json_type(schema) == "object" && is_split)
}
