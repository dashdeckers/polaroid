//! A value where anything may stand: how what is typed there is read, written, named and turned.

use serde_json::{Value, json};

/// Reads what a person typed where anything may stand: nothing as null, what JSON reads as
/// that, so digits alone are a whole number and `true` is a flag, and all else as text.
pub fn read(text: &str) -> Value {
    match text {
        "" => Value::Null,
        text => serde_json::from_str(text).unwrap_or_else(|_| json!(text)),
    }
}

/// Returns `value` as a person types it: text bare, and in quotes where it would be read as
/// something else.
pub fn written(value: &Value) -> String {
    match value {
        Value::Null => String::new(),
        Value::String(text) if read(text) == *value => text.clone(),
        value => value.to_string(),
    }
}

/// Returns what `value` was read as, in a word; none for null.
pub fn kind(value: &Value) -> Option<&'static str> {
    match value {
        Value::Null => None,
        Value::Bool(_) => Some("flag"),
        Value::Number(number) if number.is_f64() => Some("float"),
        Value::Number(_) => Some("int"),
        Value::String(_) => Some("text"),
        Value::Array(_) => Some("list"),
        Value::Object(_) => Some("object"),
    }
}

/// Returns the next thing the characters of `value` are read as: a whole number as a float, a
/// float and a flag as text, and text as the number or flag it spells. None where they are
/// read one way only.
pub fn turned(value: &Value) -> Option<Value> {
    match value {
        Value::Number(number) if !number.is_f64() => Some(json!(number.as_f64()?)),
        Value::Number(number) => {
            let float = number.as_f64()?;
            // a float without a fraction spells the whole number, so the turns come round
            Some(json!(
                match float.fract() == 0.0 && float.abs() < 2f64.powi(53) {
                    true => (float as i64).to_string(),
                    false => number.to_string(),
                }
            ))
        }
        Value::Bool(flag) => Some(json!(flag.to_string())),
        Value::String(text) => {
            Some(read(text)).filter(|read| read.is_number() || read.is_boolean())
        }
        _ => None,
    }
}
