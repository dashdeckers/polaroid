//! A kernel of a plugin as a method: a call with no receiver in the namespace of its plugin.

use polaroid_core::Pointer;
use serde_json::{Value, json};

use super::derive::arg;
use super::{Arg, Method};

/// Returns the method of the kernel `name`, its kwargs the options of `schema`, with its `$defs`.
pub(super) fn method(
    name: &str,
    schema: &Value,
) -> Method {
    let (namespace, short) = name
        .split_once('.')
        .unwrap_or(("", name));
    let required = |key: &str| {
        schema["required"]
            .as_array()
            .is_some_and(|keys| keys.contains(&json!(key)))
    };
    let whole = |property: &Value| {
        let mut whole = property.clone();
        if let (Some(defs), Some(fields)) = (schema.get("$defs"), whole.as_object_mut()) {
            fields.insert("$defs".into(), defs.clone());
        }
        whole
    };
    let options = schema["properties"]
        .as_object()
        .into_iter()
        .flatten()
        .map(|(key, property)| {
            let at = Pointer::from("/kwargs").join(key);
            Arg {
                schema: whole(property),
                ..arg(key, at, false, !required(key))
            }
        })
        .collect();
    let inputs = Arg {
        schema: json!({ "type": "array", "items": { "$ref": "#/$defs/Expr" } }),
        ..arg("inputs", Pointer::from("/inputs"), true, false)
    };
    Method {
        namespace: namespace.to_owned(),
        name: short.to_owned(),
        variant: None,
        receiver: None,
        inputs: vec![inputs],
        options,
        node: json!({ "$kernel": name, "inputs": [], "kwargs": {} }),
    }
}
