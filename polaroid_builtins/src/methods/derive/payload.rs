//! The payload of a row's node: its variant, and the parts of it that are its options.

use polaroid_core::Pointer;
use serde_json::Value;

use super::{Payload, arg};
use crate::methods::Arg;

/// Returns the variant of the enum at `at` in `node`, with its payload if it has one.
pub(super) fn variant<'a>(
    node: &'a Value,
    at: &str,
) -> Option<(&'a str, Option<&'a Value>)> {
    match node.pointer(at)? {
        Value::String(variant) => Some((variant, None)),
        Value::Object(tagged) if tagged.len() == 1 => tagged
            .iter()
            .next()
            .map(|(variant, content)| (variant.as_str(), Some(content))),
        _ => None,
    }
}

/// Returns the options `payload` finds in `content`, the payload of `kind`, or none if it is wrong.
pub(super) fn options(
    kind: &str,
    content: Option<&Value>,
    payload: Payload,
    holds: impl Fn(&str) -> bool,
) -> Option<Vec<Arg>> {
    let is_struct = content.is_some_and(Value::is_object) && !matches!(payload, Payload::Named(_));
    let is_tuple = holds(kind) || matches!(payload, Payload::Named(names) if names.len() > 1);
    let part = |key: String| {
        let at = format!("{kind}/{key}");
        (key, at)
    };
    let parts: Vec<(String, String)> = match content {
        None => Vec::new(),
        Some(Value::Object(fields)) if is_struct => fields
            .keys()
            .cloned()
            .map(part)
            .collect(),
        Some(Value::Array(parts)) if is_tuple => (0..parts.len())
            .map(|i| part(i.to_string()))
            .collect(),
        Some(_) => vec![(String::new(), kind.to_owned())],
    };
    let free: Vec<(String, String)> = parts
        .into_iter()
        .filter(|(_, at)| !holds(at))
        .collect();
    let option = |name: &str, at: &str| arg(name, Pointer::from(at), false, false);
    let has = |names: &[&str]| {
        names
            .iter()
            .all(|name| {
                free.iter()
                    .any(|(key, _)| key == name)
            })
    };
    match payload {
        Payload::Fields if is_struct || free.is_empty() => Some(
            free.iter()
                .map(|(key, at)| option(key, at))
                .collect(),
        ),
        Payload::Except(others) if is_struct && has(others) => Some(
            free.iter()
                .filter(|(key, _)| !others.contains(&key.as_str()))
                .map(|(key, at)| option(key, at))
                .collect(),
        ),
        Payload::Named(names) if names.len() == free.len() => Some(
            names
                .iter()
                .zip(&free)
                .map(|(name, (_, at))| option(name, at))
                .collect(),
        ),
        _ => None,
    }
}
