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

/// Returns the expression with a call of `method` in place of the call at `at`, on what it was on.
pub fn replaced(
    methods: &Methods,
    expr: &Value,
    at: &Pointer,
    method: &Method,
) -> Value {
    called(&removed(methods, expr, at), at, method)
}
