//! A call put on a place of an expression, replaced there, or taken away.

use polaroid_builtins::{Method, Methods};
use polaroid_core::Pointer;
use serde_json::Value;

/// Returns the expression with a call of `method` put on what stands at `at`.
pub fn called(
    expr: &Value,
    at: &Pointer,
    method: &Method,
) -> Value {
    let mut expr = expr.clone();
    if let Some(node) = expr.pointer_mut(at.as_str()) {
        *node = method.call(node.take());
    }
    expr
}

/// Returns the expression with the call that `typed` is, as Python writes it, put on what stands
/// at `at`: one of `offered` under its full name, with a text or a number in its brackets for
/// each argument that is one, in their order. None where it is no such call.
pub fn read(
    expr: &Value,
    at: &Pointer,
    offered: &[Method],
    typed: &str,
) -> Option<Value> {
    let (name, given) = typed
        .trim()
        .strip_suffix(')')?
        .split_once('(')?;
    let method = offered
        .iter()
        .find(|method| method.to_string() == name)?;
    let values = |given: &str| serde_json::from_str::<Vec<Value>>(&format!("[{given}]")).ok();
    // JSON reads double quotes alone: with one inside, or an escape, another text could be read
    let single = (!given.contains(['\\', '"'])).then(|| given.replace('\'', "\""));
    let given = values(given).or_else(|| values(&single?))?;
    let mut args = method
        .inputs
        .iter()
        .chain(&method.options);
    let mut expr = called(expr, at, method);
    let call = expr.pointer_mut(at.as_str())?;
    for value in given {
        let at = &args.next()?.at;
        let slot = call.pointer_mut(at.as_str())?;
        // an expression is given by its own chain, and starts from nothing
        let is_plain = match (&*slot, &value) {
            (Value::String(_), Value::String(_)) => true,
            (Value::Number(held), Value::Number(given)) => held.is_u64() == given.is_u64(),
            _ => false,
        };
        *slot = is_plain.then_some(value)?;
    }
    Some(expr)
}

/// Returns the expression without the call at `at`: what it was called on stands there, or null.
pub fn removed(
    methods: &Methods,
    expr: &Value,
    at: &Pointer,
) -> Value {
    let mut expr = expr.clone();
    if let Some(node) = expr.pointer_mut(at.as_str()) {
        let receiver = methods
            .read(node)
            .and_then(|method| {
                method
                    .receiver
                    .as_ref()
            })
            .and_then(|receiver| node.pointer_mut(receiver.as_str()))
            .map(Value::take);
        *node = receiver.unwrap_or_default();
    }
    expr
}

/// Returns the expression with a call of `method` in place of the call at `at`, on what it was
/// on: an argument that both take under one name and schema, but for what is said of it, stays as
/// it was given.
pub fn replaced(
    methods: &Methods,
    expr: &Value,
    at: &Pointer,
    method: &Method,
) -> Value {
    let mut replaced = called(&removed(methods, expr, at), at, method);
    // a schema's prose is its function's own, and so are the `$defs` it carries and never refers to
    let means = |schema: &Value| {
        let mut schema = schema.clone();
        let defs = schema
            .as_object_mut()
            .and_then(|keywords| {
                keywords.retain(|keyword, _| !["description", "title"].contains(&keyword.as_str()));
                keywords.shift_remove("$defs")
            });
        let refers = schema
            .to_string()
            .contains(r#""$ref""#);
        (schema, defs.filter(|_| refers))
    };
    let old = expr
        .pointer(at.as_str())
        .and_then(|node| Some((node, methods.read(node)?)));
    if let (Some((old, was)), Some(new)) = (old, replaced.pointer_mut(at.as_str())) {
        for arg in method
            .inputs
            .iter()
            .chain(&method.options)
        {
            let given = was
                .inputs
                .iter()
                .chain(&was.options)
                .find(|same| same.name == arg.name && means(&same.schema) == means(&arg.schema))
                .and_then(|same| old.pointer(same.at.as_str()));
            let Some(given) = given else {
                continue;
            };
            if let Some(slot) = new.pointer_mut(arg.at.as_str()) {
                *slot = given.clone();
            } else if let Some(kwargs) = new.get_mut("kwargs") {
                // a kernel is put with no kwarg, so there is no place for it yet
                kwargs[&arg.name] = given.clone();
            }
        }
    }
    replaced
}
