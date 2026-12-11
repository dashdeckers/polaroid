//! The methods of an expression checked against Polars' schema: every kind is one, or is listed.

mod builds;
mod calls;
mod chains;
mod defaults;
mod docs;
mod kernels;
mod schemas;

use std::collections::BTreeSet;

use polaroid_builtins::{Method, Methods};
use polaroid_core::Pointer;
use polaroid_core::schema::{expr_defs, field, open, variants};
use polars::prelude::*;
use serde_json::Value;

/// The kinds of node that no method makes, each with why.
const OTHERS: &[(&str, &str)] = &[
    ("/AnonymousFunction", "a Rust closure"),
    ("/DataTypeFunction", "about types, not values"),
    ("/Display", "no real expression"),
    ("/SubPlan", "no real expression"),
    (
        "/BinaryExpr/op/RustDivide",
        "Rust's `/`, which rounds whole numbers towards zero",
    ),
    ("/RenameAlias/function/Map", "takes a Rust closure"),
    (
        "/Selector/Union",
        "takes selectors, which are no expressions",
    ),
    (
        "/Selector/Difference",
        "takes selectors, which are no expressions",
    ),
    (
        "/Selector/ExclusiveOr",
        "takes selectors, which are no expressions",
    ),
    (
        "/Selector/Intersect",
        "takes selectors, which are no expressions",
    ),
    (
        "/Function/function/RollingExpr/function/Map",
        "takes a Rust closure",
    ),
    ("/Function/function/FoldHorizontal", "takes a Rust closure"),
    (
        "/Function/function/ReduceHorizontal",
        "takes a Rust closure",
    ),
    (
        "/Function/function/CumReduceHorizontal",
        "takes a Rust closure",
    ),
    (
        "/Function/function/CumFoldHorizontal",
        "takes a Rust closure",
    ),
    ("/Function/function/RowEncode", "inside Polars"),
    ("/Function/function/RowDecode", "inside Polars"),
    (
        "/Function/function/StringExpr/Format",
        "made by `format`, its payload from its text",
    ),
    (
        "/Function/function/StringExpr/ExtractGroups",
        "made by `str.extract_groups`, its type from its pattern",
    ),
    (
        "/Function/function/StructExpr/SelectFields",
        "takes a selector, which is no expression",
    ),
    (
        "/Function/function/StructExpr/MapFieldNames",
        "takes a Rust closure",
    ),
    (
        "/Function/function/FfiPlugin",
        "names a library by its path; a file refuses it and calls a kernel with `$kernel`",
    ),
];

/// Returns the name of each variant of the enum at `at` in Polars' schema of an expression.
fn variants_at(at: &str) -> Vec<&'static str> {
    let defs = expr_defs();
    field(defs, &defs["Expr"], &Pointer::from(at))
        .map(|schema| {
            variants(open(defs, schema))
                .into_iter()
                .map(|(name, _)| name)
                .collect()
        })
        .unwrap_or_default()
}

/// Checks whether `schema` is Polars' expression, behind its `$ref` or a nullable.
fn is_expr(schema: Option<&Value>) -> bool {
    let defs = expr_defs();
    schema.is_some_and(|schema| open(defs, schema) == &defs["Expr"])
}

/// Returns a method's namespace, name and variant, to name it in a failure.
fn label(method: &Method) -> String {
    let variant = method
        .variant
        .as_ref()
        .map(Pointer::as_str)
        .unwrap_or_default();
    format!("{}.{} ({variant})", method.namespace, method.name)
}

/// Returns the method `name` of `namespace`, the one with a receiver where there is one.
fn method<'a>(
    methods: &'a Methods,
    namespace: &str,
    name: &str,
) -> crate::Result<&'a Method> {
    let receiver = methods
        .find(namespace, name, true)
        .or(methods.find(namespace, name, false));
    Ok(receiver.ok_or(format!("no method {namespace}.{name}"))?)
}

/// Returns `expr` as the JSON a file writes.
fn json_of(expr: Expr) -> crate::Result<Value> {
    Ok(serde_json::to_value(expr)?)
}

#[test]
fn every_kind_of_expression_polars_has_is_a_method_or_is_listed_with_its_reason() {
    let methods = Methods::default();
    let read: Vec<String> = methods
        .all()
        .filter_map(|method| {
            method
                .variant
                .as_ref()
        })
        .map(|variant| {
            variant
                .as_str()
                .to_owned()
        })
        .collect();
    let listed: Vec<String> = OTHERS
        .iter()
        .map(|(kind, _)| (*kind).to_owned())
        .collect();
    let kinds: Vec<&String> = read
        .iter()
        .chain(&listed)
        .collect();
    let enums: BTreeSet<&str> = kinds
        .iter()
        .filter_map(|kind| kind.rsplit_once('/'))
        .map(|(at, _)| at)
        .chain([""])
        .collect();
    let mut problems = Vec::new();
    for at in &enums {
        let variants = variants_at(at);
        if variants.is_empty() {
            problems.push(format!("`{at}`: the schema has no enum there"));
        }
        for variant in &variants {
            let kind = format!("{at}/{variant}");
            let is_read = kinds.contains(&&kind);
            let is_split = enums
                .iter()
                .filter_map(|inner| inner.strip_prefix(kind.as_str()))
                .any(|rest| rest.is_empty() || rest.starts_with('/'));
            match (is_read, is_split) {
                (false, false) => problems.push(format!(
                    "`{kind}`: no method reads it, and it is not listed"
                )),
                (true, true) => problems.push(format!("`{kind}`: it is read and split")),
                _ => {}
            }
        }
        for kind in kinds
            .iter()
            .filter(|kind| {
                kind.rsplit_once('/')
                    .is_some_and(|(of, _)| of == *at)
            })
        {
            if !variants
                .iter()
                .any(|variant| kind.ends_with(&format!("/{variant}")))
            {
                problems.push(format!("`{kind}`: the schema has no such kind"));
            }
        }
    }
    for kind in &listed {
        if read.contains(kind) {
            problems.push(format!("`{kind}`: it is a method and listed"));
        }
    }
    assert_eq!(problems, Vec::<String>::new());
}
