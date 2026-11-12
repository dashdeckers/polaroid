//! Characters in a file where Polars keeps a byte: read as the byte, and shown as a text.

use schemars::Schema;
use serde_json::{Map, Value, json};

/// Turns the text of one ASCII character at each of `places` into its byte, as Polars reads it.
pub(crate) fn bytes(
    given: &mut Value,
    places: &[&str],
) -> Result<(), String> {
    for place in places {
        let Some(found) = given
            .pointer_mut(place)
            .filter(|found| !found.is_null())
        else {
            continue;
        };
        let byte = match found
            .as_str()
            .map(str::as_bytes)
        {
            Some(&[byte]) => byte,
            _ => {
                let such = "write one ASCII character as text, such as \";\"";
                return Err(format!("`{place}`: {such}, not {found}"));
            }
        };
        *found = Value::from(byte);
    }
    Ok(())
}

/// Puts the schema of a one-character text at `place`, copying each `$ref` on the way there.
pub(crate) fn texted(
    schema: &mut Schema,
    place: &str,
    defs: &Map<String, Value>,
) {
    let mut at = String::new();
    for key in place
        .split('/')
        .skip(1)
    {
        at = format!("{at}/properties/{key}");
        let def = schema
            .pointer(&at)
            .and_then(|found| found.get("$ref"))
            .and_then(Value::as_str)
            .and_then(|path| path.strip_prefix("#/$defs/"))
            .and_then(|name| defs.get(name));
        if let (Some(def), Some(found)) = (def, schema.pointer_mut(&at)) {
            *found = def.clone();
        }
    }
    if let Some(found) = schema.pointer_mut(&at) {
        let null = found
            .get("type")
            .and_then(Value::as_array)
            .is_some_and(|kinds| kinds.contains(&json!("null")));
        let kind = match null {
            true => json!(["string", "null"]),
            false => json!("string"),
        };
        *found = json!({ "type": kind, "pattern": "^[\\x00-\\x7F]$" });
    }
}
