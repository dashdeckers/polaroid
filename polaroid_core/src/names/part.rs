//! The part of a named thing that a reference reads: all of it, the part at `at`, or a `part`.

use serde_json::Value;

use super::Reference;
use crate::fault::Pointer;

/// Checks whether `at` is a JSON pointer: empty, or starting with a slash.
pub(super) fn is_pointer(at: &str) -> bool {
    at.is_empty() || at.starts_with('/')
}

/// Returns the part of `named` that `reference` reads: all of it, the part at `at`, or a `part`.
pub(super) fn meant(
    named: &Value,
    reference: &Reference,
) -> Result<Value, String> {
    let root = Reference {
        at: "",
        part: None,
        ..reference.clone()
    };
    let mut found = named;
    for key in Pointer::from(reference.at).keys() {
        let part = match found {
            Value::Object(fields) => fields.get(&key),
            Value::Array(rows) => match key.parse::<usize>() {
                Ok(row) => rows.get(row),
                Err(_) => return Err(format!("`{root}` is a list: name a row, as `{root}[0]`")),
            },
            _ => None,
        };
        found = part.ok_or_else(|| format!("there is no `{reference}`"))?;
    }
    match (reference.part, found) {
        (None, _) => Ok(found.clone()),
        (Some("keys"), Value::Object(fields)) => Ok(fields
            .keys()
            .cloned()
            .collect()),
        (Some("values"), Value::Object(fields)) => Ok(fields
            .values()
            .cloned()
            .collect()),
        (Some("keys" | "values"), _) => Err(format!(
            "there is no `{reference}`: an object alone has those"
        )),
        (Some(part), _) => Err(format!(
            "`{root}` has its `keys` and its `values`, but no `{part}`"
        )),
    }
}
