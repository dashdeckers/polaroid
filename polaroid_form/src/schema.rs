//! Reading a schema for a form: what is written beside a `$ref` or behind it, and where to start.

use polaroid_core::schema::{follow, is_expr, json_type, takes_null};
use serde_json::{Map, Value};

use crate::choice::first;
use crate::kind::arms;
use crate::number::Number;

/// Returns the keyword `key` of `schema`, as written beside its `$ref` or else behind it.
pub(crate) fn keyword<'a>(
    defs: &'a Value,
    schema: &'a Value,
    key: &str,
) -> Option<&'a Value> {
    schema
        .get(key)
        .or_else(|| drawn(defs, schema).get(key))
}

/// Returns the schema a place is drawn by: behind its `$ref`, its one arm, the first of an `allOf`.
pub(crate) fn drawn<'a>(
    defs: &'a Value,
    schema: &'a Value,
) -> &'a Value {
    let schema = follow(defs, schema);
    let first = schema["allOf"]
        .as_array()
        .and_then(|parts| parts.first());
    match (first, &arms(schema)[..]) {
        (Some(part), _) | (None, &[part]) => drawn(defs, part),
        _ => schema,
    }
}

/// Returns a value to start a place of `schema` from: its default, null where it may be, a blank.
pub(crate) fn start(
    defs: &Value,
    schema: &Value,
) -> Value {
    started(defs, schema, &mut Vec::new())
}

/// Returns what `start` returns, with null for a def that is being started already, in `inside`.
pub(crate) fn started<'a>(
    defs: &'a Value,
    schema: &'a Value,
    inside: &mut Vec<&'a str>,
) -> Value {
    if let Some(default) = keyword(defs, schema, "default") {
        return default.clone();
    }
    let def = schema["$ref"].as_str();
    let is_circle = def.is_some_and(|def| inside.contains(&def));
    if takes_null(defs, schema) || is_expr(defs, schema) || is_circle {
        return Value::Null;
    }
    inside.extend(def);
    let blank = blank(defs, drawn(defs, schema), inside);
    inside.truncate(inside.len() - def.iter().len());
    blank
}

/// Returns the least a place of `schema` can hold: its first choice, or the blank of its type.
pub(crate) fn blank<'a>(
    defs: &'a Value,
    schema: &'a Value,
    inside: &mut Vec<&'a str>,
) -> Value {
    if let Some(first) = first(defs, schema, inside) {
        return first;
    }
    match json_type(schema) {
        "boolean" => false.into(),
        "integer" | "number" => Number::of(schema)
            .start()
            .into(),
        "string" => "".into(),
        "array"
            if schema
                .get("prefixItems")
                .is_some() =>
        {
            schema["prefixItems"]
                .as_array()
                .into_iter()
                .flatten()
                .map(|part| started(defs, part, inside))
                .collect()
        }
        "array" => (0..schema["minItems"]
            .as_u64()
            .unwrap_or(0))
            .map(|_| started(defs, &schema["items"], inside))
            .collect(),
        "object" => schema["required"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
            .map(|key| {
                (
                    key.to_owned(),
                    started(defs, &schema["properties"][key], inside),
                )
            })
            .collect::<Map<String, Value>>()
            .into(),
        _ => Value::Null,
    }
}
