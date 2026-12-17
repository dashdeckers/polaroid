//! Each argument of a method found in Polars' schema of an expression, and each name once.

use std::collections::BTreeSet;

use polaroid_builtins::Methods;
use polaroid_core::Pointer;
use polaroid_core::schema::{expr_defs, field, step};
use polars::prelude::*;
use serde_json::json;

use super::{is_expr, json_of, label};

#[test]
fn every_receiver_and_input_of_a_method_is_an_expression_in_polars_schema() {
    let defs = expr_defs();
    for method in Methods::default().all() {
        let receiver = method
            .receiver
            .iter()
            .all(|at| is_expr(field(defs, &defs["Expr"], at)));
        let inputs = method
            .inputs
            .iter()
            .all(|input| match input.is_variadic {
                true => is_expr(step(defs, &input.schema, "0")),
                false => is_expr(Some(&input.schema)),
            });
        assert!(receiver && inputs, "{}", label(method));
    }
}

#[test]
fn every_option_of_a_method_is_a_part_of_its_node_in_polars_schema() {
    for method in Methods::default().all() {
        let variant = method
            .variant
            .as_ref()
            .map(Pointer::as_str)
            .unwrap_or_default();
        let holder = variant
            .rsplitn(3, '/')
            .last()
            .unwrap_or_default();
        for option in &method.options {
            let at = option.at.as_str();
            let part = at == variant || at.starts_with(&format!("{variant}/"));
            let beside = at == format!("{holder}/{}", option.name);
            let found = !option
                .schema
                .is_null()
                && !is_expr(Some(&option.schema));
            assert!((part || beside) && found, "{}: {option:?}", label(method));
        }
    }
}

#[test]
fn every_name_in_a_namespace_is_one_method_with_a_receiver_and_one_without_at_most() {
    let mut seen = BTreeSet::new();
    for method in Methods::default().all() {
        let name = (
            method
                .namespace
                .clone(),
            method.name.clone(),
            method
                .receiver
                .is_some(),
        );
        assert!(seen.insert(name.clone()), "{name:?} is in the table twice");
    }
}

#[test]
fn a_method_reads_as_its_name_after_its_namespace_and_a_function_after_pl_where_it_has_none() {
    let methods = Methods::default();
    let read = |namespace: &str, name: &str, receiver: bool| {
        methods
            .find(namespace, name, receiver)
            .map(ToString::to_string)
    };
    assert_eq!(read("", "gt", true).as_deref(), Some("gt"));
    assert_eq!(
        read("str", "len_chars", true).as_deref(),
        Some("str.len_chars")
    );
    assert_eq!(read("", "col", false).as_deref(), Some("pl.col"));
    assert_eq!(read("cs", "all", false).as_deref(), Some("cs.all"));
}

#[test]
fn a_field_beside_the_kind_of_a_node_is_an_option_of_its_method() -> crate::Result {
    let node = json_of(col("a").shuffle(Some(7)))?;
    let methods = Methods::default();
    let shuffle = methods
        .read(&node)
        .ok_or("no method reads it")?;
    let seed = shuffle
        .options
        .iter()
        .find(|option| option.name == "seed")
        .ok_or("no seed")?;
    assert_eq!(shuffle.name, "shuffle");
    assert_eq!(node.pointer(seed.at.as_str()), Some(&json!(7)));
    let window = RollingOptionsFixedWindow {
        window_size: 3,
        ..Default::default()
    };
    let node = json_of(col("a").rolling_mean(window))?;
    let rolling = methods
        .read(&node)
        .ok_or("no method reads it")?;
    let options = rolling
        .options
        .iter()
        .find(|option| option.name == "options")
        .and_then(|option| node.pointer(option.at.as_str()))
        .ok_or("no options")?;
    assert_eq!(rolling.name, "rolling_mean");
    assert_eq!(options["window_size"], json!(3));
    Ok(())
}
