//! The key a schema does not list, refused at its place before the args are read.

use serde_json::Value;

use crate::fault::{Pointer, Refusal};
use crate::schema::{json_type, open, step};

/// Refuses the first key in `args` that the schema does not list, at its place in the args.
pub(super) fn unknown(
    defs: &Value,
    schema: &Value,
    args: &Value,
) -> Result<(), Refusal> {
    match first(defs, schema, args, &Pointer::from("")) {
        Some(at) => {
            let key = at
                .keys()
                .last()
                .unwrap_or_default();
            Err(Refusal {
                at: Some(at),
                ..Refusal::of(format!("there is no field `{key}`"))
            })
        }
        None => Ok(()),
    }
}

/// Returns the place of the first key in `value` that `schema` does not list.
fn first(
    defs: &Value,
    schema: &Value,
    value: &Value,
    at: &Pointer,
) -> Option<Pointer> {
    let object = open(defs, schema);
    let lists = value.is_object()
        && json_type(object) == "object"
        && object["properties"].is_object()
        && object["additionalProperties"] != true;
    let inner = |key: &str, field: &Value| match step(defs, schema, key) {
        Some(schema) => first(defs, schema, field, &at.join(key)),
        None => lists.then(|| at.join(key)),
    };
    match value {
        Value::Object(fields) => fields
            .iter()
            .find_map(|(key, field)| inner(key, field)),
        Value::Array(items) => items
            .iter()
            .enumerate()
            .find_map(|(row, item)| inner(&row.to_string(), item)),
        _ => None,
    }
}
