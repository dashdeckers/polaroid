//! A kernel of a plugin as a method: a call with no receiver in the namespace of its plugin.

use polaroid_core::Pointer;
use serde_json::{Value, json};

use super::{Arg, Method};

/// Returns the method of the kernel `name`: its inputs a list, its kwargs the options `schema` has.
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
    let options = schema["properties"]
        .as_object()
        .into_iter()
        .flatten()
        .map(|(key, property)| Arg {
            name: key.clone(),
            at: Pointer::from("/kwargs").join(key),
            is_variadic: false,
            is_optional: !required(key),
            schema: property.clone(),
        })
        .collect();
    let inputs = Arg {
        name: "inputs".into(),
        at: Pointer::from("/inputs"),
        is_variadic: true,
        is_optional: false,
        schema: json!({ "type": "array", "items": { "$ref": "#/$defs/Expr" } }),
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
