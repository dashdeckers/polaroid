//! Characters in a file where Polars keeps a byte: read as the byte, and shown as a text.

use schemars::Schema;
use serde_json::{Map, Value, json};

/// Turns the text of one ASCII character at each of `places` into its byte, as Polars reads it:
/// the character, or the escape of a tab or of an end of a line, which no key types.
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
            Some(br"\t") => b'\t',
            Some(br"\n") => b'\n',
            Some(br"\r") => b'\r',
            _ => {
                let example = "write one ASCII character as text, such as \";\" or \"\\t\"";
                return Err(format!("`{place}`: {example}, not {found}"));
            }
        };
        *found = Value::from(byte);
    }
    Ok(())
}

/// Turns the byte at each of `places` into its text, as `bytes` reads it.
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
            *found = match byte {
                b'\t' => json!(r"\t"),
                b'\n' => json!(r"\n"),
                b'\r' => json!(r"\r"),
                byte => json!(char::from(byte)),
            };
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
        found.insert("pattern".to_owned(), json!(r"^([\x00-\x7F]|\\[tnr])$"));
    }
}

/// Returns the place of `key`'s schema below `at`, and copies only the `$ref`s on the way there.
fn below(
    schema: &mut Schema,
    at: &str,
    key: &str,
    defs: &Map<String, Value>,
) -> Option<String> {
    let steps = steps(schema.pointer(at)?, key, defs, &mut Vec::new())?;
    let mut place = at.to_owned();
    for step in steps {
        place.push_str(&step);
        if let Some(Value::Object(found)) = schema.pointer_mut(&place) {
            copied(found, defs);
        }
    }
    Some(place)
}

/// Returns the steps from `node` to `key`'s schema through `anyOf`, `oneOf` and each `$ref` once.
fn steps(
    node: &Value,
    key: &str,
    defs: &Map<String, Value>,
    seen: &mut Vec<String>,
) -> Option<Vec<String>> {
    if let Some(name) = node
        .get("$ref")
        .and_then(Value::as_str)
        .and_then(|path| path.strip_prefix("#/$defs/"))
    {
        if seen
            .iter()
            .any(|known| known == name)
        {
            return None;
        }
        seen.push(name.to_owned());
        let rest = steps(defs.get(name)?, key, defs, seen);
        seen.pop();
        return rest.map(|rest| [vec![String::new()], rest].concat());
    }
    let field = format!("/properties/{key}");
    if node
        .pointer(&field)
        .is_some()
    {
        return Some(vec![field]);
    }
    ["anyOf", "oneOf"]
        .into_iter()
        .flat_map(|choice| {
            let options = node
                .get(choice)
                .and_then(Value::as_array)
                .into_iter()
                .flatten();
            options
                .enumerate()
                .map(move |(option, found)| (format!("/{choice}/{option}"), found))
        })
        .find_map(|(step, option)| {
            let rest = steps(option, key, defs, seen)?;
            Some([vec![step], rest].concat())
        })
}

/// Replaces the `$ref` of `found` with a copy of the schema it names, under what is written
/// beside it; `$defs` stay as they are.
pub(crate) fn copied(
    found: &mut Map<String, Value>,
    defs: &Map<String, Value>,
) {
    let def = found
        .get("$ref")
        .and_then(Value::as_str)
        .and_then(|path| path.strip_prefix("#/$defs/"))
        .and_then(|name| defs.get(name))
        .cloned();
    if let Some(Value::Object(mut def)) = def {
        found.remove("$ref");
        def.append(found);
        *found = def;
    }
}
