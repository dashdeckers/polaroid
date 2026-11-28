//! Calls of methods: each node Polars reads back, one method reads it, and it comes apart and back.

use polaroid_builtins::{Method, Methods};
use polaroid_core::Pointer;
use polars::prelude::*;
use serde_json::{Value, json};

use super::kernels::kernels;
use super::label;

/// Returns the node of `method` on a column `receiver`, each input a column of its name.
pub(super) fn filled(method: &Method) -> Value {
    let mut node = method.call(json!({ "Column": "receiver" }));
    for input in method
        .inputs
        .iter()
        .filter(|input| !input.is_optional)
    {
        let column = json!({ "Column": input.name });
        if let Some(slot) = node.pointer_mut(input.at.as_str()) {
            match input.is_variadic {
                true => *slot = json!([column]),
                false if slot.is_null() => *slot = column,
                false => {}
            }
        }
    }
    node
}

#[test]
fn every_method_makes_a_node_that_polars_reads_back_unchanged_and_no_other_method_reads() {
    let methods = Methods::default();
    let mut problems = Vec::new();
    for method in methods.all() {
        let node = filled(method);
        let back = serde_json::from_value::<Expr>(node.clone())
            .map_err(|e| e.to_string())
            .and_then(|expr| serde_json::to_value(expr).map_err(|e| e.to_string()));
        match back {
            Ok(back) if back == node => {}
            Ok(back) => problems.push(format!("{}: Polars gives back {back}", label(method))),
            Err(e) => problems.push(format!("{}: {e}", label(method))),
        }
        let readers: Vec<String> = methods
            .all()
            .filter(|other| other.reads(&node))
            .map(label)
            .collect();
        if readers != [label(method)] {
            problems.push(format!("{}: read by {readers:?}", label(method)));
        }
    }
    assert_eq!(problems, Vec::<String>::new());
}

/// Puts `value` at `at` in `node`: in its place, else at the end of its list or into its object.
pub(super) fn put(
    node: &mut Value,
    at: &Pointer,
    value: Value,
) {
    if let Some(slot) = node.pointer_mut(at.as_str()) {
        *slot = value;
    } else if let Some((parent, key)) = at
        .as_str()
        .rsplit_once('/')
    {
        match node.pointer_mut(parent) {
            Some(Value::Array(items)) => items.push(value),
            Some(Value::Object(fields)) => {
                fields.insert(key.to_owned(), value);
            }
            _ => {}
        }
    }
}

#[test]
fn a_node_taken_apart_at_its_methods_pointers_and_put_back_together_is_the_same_node() {
    for method in Methods::new(&kernels()).all() {
        let mut node = filled(method);
        for arg in method
            .inputs
            .iter()
            .chain(&method.options)
        {
            if node
                .pointer(arg.at.as_str())
                .is_none()
            {
                put(&mut node, &arg.at, json!({ "Column": arg.name }));
            }
        }
        let receiver = method
            .receiver
            .as_ref()
            .and_then(|at| node.pointer(at.as_str()))
            .cloned()
            .unwrap_or_default();
        let mut again = method.call(receiver);
        for arg in method
            .inputs
            .iter()
            .chain(&method.options)
        {
            if let Some(value) = node.pointer(arg.at.as_str()) {
                put(&mut again, &arg.at, value.clone());
            }
        }
        assert_eq!(again, node, "{}", label(method));
    }
}
