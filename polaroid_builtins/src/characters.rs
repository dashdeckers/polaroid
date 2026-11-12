//! Characters in a file where Polars keeps a byte: read as the byte, and shown as a text.

use schemars::Schema;
use serde_json::{Map, Value, json};

/// Turns the text of one ASCII character at each of `places` into its byte, as Polars reads it.
pub(crate) fn bytes(
    given: &mut Value,
    places: &[&str],
) -> Result<(), String> {
    for place in places {
        let Some(found) = given.pointer_mut(place) else {
            continue;
        };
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
    if let Some(found) = schema
        .pointer_mut(&at)
        .and_then(Value::as_object_mut)
    {
        found.retain(|key, _| key == "description");
        found.insert("type".to_owned(), json!("string"));
        found.insert("pattern".to_owned(), json!("^[\\x00-\\x7F]$"));
    }
}
