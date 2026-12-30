//! A kernel of a plugin as a method: a call with no receiver in the namespace of its plugin.

use polaroid_core::Pointer;
use polaroid_core::kernels::Takes;
use serde_json::{Value, json};

use super::derive::arg;
use super::{Arg, Method};

/// Returns the method of the kernel `name`: an input for each it `takes`, null in a new call, and
/// an option for each kwarg, its schema with the `$defs`.
pub(super) fn method(
    name: &str,
    takes: &Takes,
) -> Method {
    let schema = &takes.kwargs;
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
    let inputs = takes
        .inputs
        .iter()
        .enumerate()
        .map(|(row, input)| {
            let at = Pointer::from("/inputs").join(&row.to_string());
            Arg {
                schema: json!({ "$ref": "#/$defs/Expr" }),
                ..arg(input, at, false, false)
            }
        })
        .collect();
    Method {
        namespace: namespace.to_owned(),
        name: short.to_owned(),
        variant: None,
        receiver: None,
        inputs,
        options,
        node: json!({
            "$kernel": name,
            "inputs": vec![Value::Null; takes.inputs.len()],
            "kwargs": {},
        }),
    }
}
