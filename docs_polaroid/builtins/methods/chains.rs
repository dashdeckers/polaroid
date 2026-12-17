//! A chain of calls read back to its root, and references in one.

use polaroid_builtins::{Method, Methods};
use polars::prelude::*;
use serde_json::{Value, json};

use super::{json_of, method};
use crate::Result;

/// Returns the value of the argument `name` of `method` in `node`.
fn argument<'a>(
    method: &Method,
    node: &'a Value,
    name: &str,
) -> Option<&'a Value> {
    let arg = method
        .inputs
        .iter()
        .chain(&method.options)
        .find(|arg| arg.name == name)?;
    node.pointer(arg.at.as_str())
}

#[test]
fn a_chain_reads_from_its_last_call_back_to_its_root() -> Result {
    let chain = json_of(
        col("names")
            .list()
            .drop_nulls()
            .list()
            .sort(SortOptions::default())
            .list()
            .contains(lit("x"), true)
            .not()
            .alias("found"),
    )?;
    let methods = Methods::default();
    let mut names = Vec::new();
    let mut node = &chain;
    while let Some(method) = methods.read(node) {
        names.push(method.name.as_str());
        let Some(receiver) = method
            .receiver
            .as_ref()
            .and_then(|at| node.pointer(at.as_str()))
        else {
            break;
        };
        node = receiver;
    }
    assert_eq!(
        names,
        [
            "alias",
            "not_",
            "contains",
            "sort",
            "drop_nulls",
            "col"
        ]
    );
    assert_eq!(*node, json!({ "Column": "names" }));
    let contains = method(&methods, "list", "contains")?;
    let found = chain
        .pointer("/Alias/0/Function/input/0")
        .ok_or("no call of contains")?;
    assert_eq!(argument(contains, found, "item"), Some(&json_of(lit("x"))?));
    assert_eq!(argument(contains, found, "nulls_equal"), Some(&json!(true)));
    Ok(())
}

#[test]
fn a_reference_is_no_method_and_may_stand_wherever_a_receiver_or_an_argument_does() -> Result {
    let methods = Methods::default();
    let hole = json!({ "$arg": "x" });
    assert_eq!(methods.read(&hole), None);
    let contains = method(&methods, "list", "contains")?;
    let mut node = contains.call(hole);
    let item = contains
        .inputs
        .first()
        .ok_or("no input")?;
    if let Some(slot) = node.pointer_mut(item.at.as_str()) {
        *slot = json!({ "$expr": "limit" });
    }
    let flag = contains
        .options
        .first()
        .ok_or("no option")?;
    if let Some(slot) = node.pointer_mut(flag.at.as_str()) {
        *slot = json!({ "$value": "flag" });
    }
    assert_eq!(methods.read(&node), Some(contains));
    Ok(())
}

#[test]
fn a_name_under_a_literal_is_that_name_and_no_call_of_lit() -> Result {
    let methods = Methods::default();
    let lit = method(&methods, "", "lit")?;
    assert_eq!(
        methods.read(&json!({ "Literal": { "Dyn": { "Int": 1 } } })),
        Some(lit)
    );
    assert_eq!(
        methods.read(&json!({ "Literal": { "$value": "top" } })),
        None
    );
    Ok(())
}
