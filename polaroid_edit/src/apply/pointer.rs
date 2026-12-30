//! A value put below the keys of a JSON pointer, with the objects the keys need.

use polaroid_core::names::Kind;
use serde_json::{Map, Value, json};

/// Puts `value` below `keys` in `whole`, or takes that part out; the whole taken out is `empty`.
/// The inputs that a kernel's call lacks before the one put are null.
pub(super) fn put_in(
    whole: &mut Value,
    keys: &[String],
    value: Option<Value>,
    empty: Value,
) -> Result<(), String> {
    let Some((last, above)) = keys.split_last() else {
        *whole = value.unwrap_or(empty);
        return Ok(());
    };
    let makes = value.is_some();
    let mut parent = whole;
    for (key, next) in above
        .iter()
        .zip(&keys[1..])
    {
        // the file may leave out the last inputs of a call, or all of them
        if makes
            && key == "inputs"
            && let Some(call) = parent.as_object_mut()
            && call.contains_key(Kind::Kernel.key())
            && let Ok(at) = next.parse::<usize>()
            && let Value::Array(inputs) = call
                .entry(key)
                .or_insert_with(|| json!([]))
        {
            inputs.resize(at.max(inputs.len()), Value::Null);
        }
        match child(parent, key, makes)? {
            Some(found) => parent = found,
            None => return Ok(()),
        }
    }
    match (opened(parent, makes), value) {
        (Value::Object(fields), Some(value)) => {
            fields.insert(last.clone(), value);
        }
        (Value::Object(fields), None) => {
            fields.shift_remove(last);
        }
        (Value::Array(items), value) => return item(items, last, value),
        (_, None) => {}
        (other, Some(_)) => return Err(no_key(other, last)),
    }
    Ok(())
}

/// Returns the part of `parent` at `key`, made as null where a put needs it and an object lacks it.
fn child<'a>(
    parent: &'a mut Value,
    key: &str,
    makes: bool,
) -> Result<Option<&'a mut Value>, String> {
    if makes && let Some(why) = lack(parent, key) {
        return Err(why);
    }
    Ok(match opened(parent, makes) {
        Value::Object(fields) => match makes {
            true => Some(
                fields
                    .entry(key)
                    .or_insert(Value::Null),
            ),
            false => fields.get_mut(key),
        },
        Value::Array(items) => key
            .parse::<usize>()
            .ok()
            .and_then(|at| items.get_mut(at)),
        _ => None,
    })
}

/// Says why `parent` has no part at `key` for a put to go into, if it has none and can have none.
fn lack(
    parent: &Value,
    key: &str,
) -> Option<String> {
    match parent {
        Value::Object(_) | Value::Null => None,
        Value::Array(items) => {
            let is_item = key
                .parse::<usize>()
                .is_ok_and(|at| at < items.len());
            (!is_item).then(|| format!("a list of {} has no item `{key}`", items.len()))
        }
        other => Some(no_key(other, key)),
    }
}

/// Returns `parent`, as an empty object where it is null and a put needs it to hold a key.
fn opened(
    parent: &mut Value,
    makes: bool,
) -> &mut Value {
    if parent.is_null() && makes {
        *parent = Value::Object(Map::new());
    }
    parent
}

/// Puts `value` at the index `key` of a list, its length adding an item, or takes the item out.
fn item(
    items: &mut Vec<Value>,
    key: &str,
    value: Option<Value>,
) -> Result<(), String> {
    let length = items.len();
    let at = key
        .parse::<usize>()
        .map_err(|_| format!("`{key}` is no item of a list"))?;
    match (value, items.get_mut(at)) {
        (Some(value), Some(item)) => *item = value,
        (Some(value), None) if at == length => items.push(value),
        (Some(_), None) => return Err(format!("a list of {length} has no item `{key}`")),
        (None, Some(_)) => {
            items.remove(at);
        }
        (None, None) => {}
    }
    Ok(())
}

/// Says that `value` holds no key, being neither an object nor a list.
fn no_key(
    value: &Value,
    key: &str,
) -> String {
    format!("`{value}` is neither an object nor a list, so it has no `{key}`")
}
