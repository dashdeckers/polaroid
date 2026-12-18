//! A literal and a plain value as Python writes them.

use polaroid_core::names::reference;
use serde_json::{Number, Value, json};

/// Returns a plain literal as Python writes it; none for any other node.
pub(crate) fn literal(node: &Value) -> Option<String> {
    let value = &node["Literal"];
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
        (Value::Object(tagged), Some(dtype)) if tagged.len() == 1 => {
            let (tag, open, close) = tag("Literal");
            format!("{tag}{open}{dtype}{close}")
        }
        (Value::Null, _) => "None".to_owned(),
        (Value::Bool(true), _) => "True".to_owned(),
        (Value::Bool(false), _) => "False".to_owned(),
        _ => value.to_string(),
    }
}

/// Returns the tag of a variant as Python writes it, with what stands between it and what the
/// variant holds, and after that: `pl.` before a data type that is named outright, which the
/// file tags `Literal`, and else the tag before round brackets.
pub fn tag(tag: &str) -> (&str, &'static str, &'static str) {
    match tag {
        "Literal" => ("pl", ".", ""),
        tag => (tag, "(", ")"),
    }
}

/// Returns a plain literal as a person types it: a text in quotes only where it would read as
/// something else without them.
pub fn typed(node: &Value) -> Option<String> {
    let value = &node["Literal"];
    let text = value["Dyn"]["Str"]
        .as_str()
        .or(value["Scalar"]["String"].as_str());
    match text {
        Some(text) if is_bare(text) => Some(text.to_owned()),
        Some(text) => Some(format!("\"{text}\"")),
        None => literal(node),
    }
}

/// Checks whether `typed` stands for the very text it is: no number, no word of Python's, and
/// in no quotes.
pub fn is_bare(typed: &str) -> bool {
    literal_of(typed)["Scalar"]["String"] == *typed
}

/// Returns the literal that `typed` stands for: a number, `True`, `False`, `None`, else a text.
pub fn literal_of(typed: &str) -> Value {
    // quotes of either kind stand about a text, as Python has them
    let quoted = ['"', '\'']
        .into_iter()
        .find_map(|quote| {
            typed
                .strip_prefix(quote)?
                .strip_suffix(quote)
        });
    match (typed.parse::<Number>(), typed) {
        (Ok(number), _) if number.is_f64() => json!({ "Dyn": { "Float": number } }),
        (Ok(number), _) => json!({ "Dyn": { "Int": number } }),
        (Err(_), "True") => json!({ "Scalar": { "Boolean": true } }),
        (Err(_), "False") => json!({ "Scalar": { "Boolean": false } }),
        (Err(_), "None") => json!({ "Scalar": { "Null": "Null" } }),
        (Err(_), _) => json!({ "Scalar": { "String": quoted.unwrap_or(typed) } }),
    }
}
