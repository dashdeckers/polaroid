//! A literal and a plain value as Python writes them.

use polaroid_core::names::reference;
use serde_json::Value;

/// Returns a plain literal as Python writes it, or the value it names; none for any other node.
pub(super) fn literal(node: &Value) -> Option<String> {
    let value = &node["Literal"];
    if let Some(named) = reference(value) {
        return Some(named.to_string());
    }
    let is_null = value["Scalar"]["Null"].is_string();
    [
        &value["Dyn"]["Int"],
        &value["Dyn"]["Float"],
        &value["Dyn"]["Str"],
        &value["Scalar"]["String"],
        &value["Scalar"]["Boolean"],
    ]
    .into_iter()
    .find(|found| !found.is_null())
    .map(plain)
    .or_else(|| is_null.then(|| "None".to_owned()))
}

/// Returns a value that is no expression as Python writes it; a named data type is `pl.Name`.
pub(super) fn plain(value: &Value) -> String {
    if let Some(named) = reference(value) {
        return named.to_string();
    }
    match (value, value["Literal"].as_str()) {
        (Value::Object(tagged), Some(dtype)) if tagged.len() == 1 => format!("pl.{dtype}"),
        (Value::Null, _) => "None".to_owned(),
        (Value::Bool(true), _) => "True".to_owned(),
        (Value::Bool(false), _) => "False".to_owned(),
        _ => value.to_string(),
    }
}
