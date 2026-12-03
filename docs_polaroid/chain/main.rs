//! The chain's tests: each one pins a rule of the handbook, and its name says the rule.

mod call;
mod fits;
mod links;
mod text;

use std::error::Error;

use polaroid_builtins::{Method, Methods};
use polars::prelude::Expr;
use serde_json::Value;

/// What a test returns, so that it can use `?`.
type Result<T = ()> = std::result::Result<T, Box<dyn Error>>;

/// Returns `expr` as the JSON a file writes.
fn json_of(expr: Expr) -> Result<Value> {
    Ok(serde_json::to_value(expr)?)
}

/// Returns the method `name` of `namespace` that is called on an expression.
fn method<'a>(
    methods: &'a Methods,
    namespace: &str,
    name: &str,
) -> Result<&'a Method> {
    Ok(methods
        .find(namespace, name, true)
        .ok_or("no such method")?)
}
