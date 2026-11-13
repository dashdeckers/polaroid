//! Characters in a file where Polars keeps a byte: read as the byte, and shown as a text.

use schemars::Schema;
use serde::de::DeserializeOwned;
use serde_json::{Map, Value, json};

/// Turns the text of one ASCII character at each of `places` into its byte, as Polars reads it.
pub(crate) fn bytes(
    given: &mut Value,
    places: &[&str],
    nulls: &[&str],
) -> Result<(), String> {
    for place in places {
        let Some(found) = given.pointer_mut(place) else {
            continue;
        };
        if found.is_null() && nulls.contains(place) {
            continue;
        }
        let byte = match found
            .as_str()
            .map(str::as_bytes)
        {
            Some(&[byte]) => byte,
            _ => {
                let example = "write one ASCII character as text, such as \";\"";
                return Err(format!("`{place}`: {example}, not {found}"));
            }
        };
        *found = Value::from(byte);
    }
    Ok(())
}

/// Returns the places among `places` where `T` reads `null`, each tried on `python`, its defaults.
pub(crate) fn nulls<T: DeserializeOwned>(
    python: &Value,
    places: &[&'static str],
) -> Vec<&'static str> {
    places
        .iter()
        .filter(|place| {
            let mut tried = python.clone();
            tried
                .pointer_mut(place)
                .map(|found| *found = Value::Null)
                .is_some()
                && serde_json::from_value::<T>(tried).is_ok()
        })
        .copied()
        .collect()
}

/// Turns the byte at each of `places` into its text of one character, as a file writes it.
pub(crate) fn texts(
    options: &mut Value,
    places: &[&str],
) {
    for place in places {
        let Some(found) = options.pointer_mut(place) else {
            continue;
        };
        if let Some(byte) = found
            .as_u64()
            .and_then(|byte| u8::try_from(byte).ok())
        {
            *found = Value::from(char::from(byte).to_string());
        }
    }
}

/// Puts the schema of a one-character text at `place`, or of null too if `null` is true.
pub(crate) fn texted(
    schema: &mut Schema,
    place: &str,
    defs: &Map<String, Value>,
    null: bool,
) {
    let at = place
        .split('/')
        .skip(1)
        .try_fold(String::new(), |at, key| below(schema, &at, key, defs));
    if let Some(found) = at
        .and_then(|at| schema.pointer_mut(&at))
        .and_then(Value::as_object_mut)
    {
        found.retain(|key, _| key == "description");
        let kind = match null {
            true => json!(["string", "null"]),
            false => json!("string"),
        };
        found.insert("type".to_owned(), kind);
        found.insert("pattern".to_owned(), json!("^[\\x00-\\x7F]$"));
    }
}

/// Returns the place of `key`'s schema below `at`, through `anyOf` and `oneOf`, copying `$ref`s.
fn below(
    schema: &mut Schema,
    at: &str,
    key: &str,
    defs: &Map<String, Value>,
) -> Option<String> {
    copied(schema, at, defs);
    let field = format!("{at}/properties/{key}");
    if schema
        .pointer(&field)
        .is_some()
    {
        copied(schema, &field, defs);
        return Some(field);
    }
    for choice in ["anyOf", "oneOf"] {
        let options = schema
            .pointer(&format!("{at}/{choice}"))
            .and_then(Value::as_array)
            .map_or(0, Vec::len);
        for option in 0..options {
            if let Some(found) = below(schema, &format!("{at}/{choice}/{option}"), key, defs) {
                return Some(found);
            }
        }
    }
    None
}

/// Replaces the `$ref` at `at` with a copy of the schema it names; `$defs` stay as they are.
fn copied(
    schema: &mut Schema,
    at: &str,
    defs: &Map<String, Value>,
) {
    let def = schema
        .pointer(at)
        .and_then(|found| found.get("$ref"))
        .and_then(Value::as_str)
        .and_then(|path| path.strip_prefix("#/$defs/"))
        .and_then(|name| defs.get(name))
        .cloned();
    if let (Some(def), Some(found)) = (def, schema.pointer_mut(at)) {
        *found = def;
    }
}
