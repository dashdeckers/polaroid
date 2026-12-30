//! Resolving a name: an expression or a value put in its place, as deep as it goes.

use polaroid_core::{Document, Node, Stage};
use serde_json::{Value, json};

use super::{alias, binary, col, document, expr, first, lit, node, resolved, shop, why};

/// Returns a node that adds a column for each of these expressions.
fn priced(names: &[&str]) -> Node {
    let exprs: Vec<Value> = names
        .iter()
        .map(|name| expr(name))
        .collect();
    node("with_columns", json!({ "exprs": exprs }), json!({}))
}

#[test]
fn args_without_a_reference_are_returned_as_they_are() {
    let args = json!({ "exprs": [col("price")], "more": { "deep": [1, "a", null] } });
    let out = node("with_columns", args.clone(), json!({}));
    assert_eq!(resolved(&document(shop()), &out), Ok(args));
}

#[test]
fn an_expression_named_by_another_is_put_in_its_place() {
    let read = resolved(&document(shop()), &priced(&["gross"]));
    let rate = read.map(|args| {
        args["exprs"][0]["Alias"][0]["BinaryExpr"]["right"]["BinaryExpr"]["right"].clone()
    });
    assert_eq!(rate, Ok(lit(0.19)));
}

#[test]
fn an_expression_built_on_others_is_resolved_all_the_way_down() {
    let read = resolved(&document(shop()), &priced(&["gross", "gross_total"]))
        .map(|args| args.to_string())
        .unwrap_or_default();
    assert!(!read.contains("$expr"), "{read}");
    assert!(read.contains("quantity"), "{read}");
}

#[test]
fn a_name_is_resolved_once_for_each_thing_it_is_given() {
    let mut shop = document(json!({ "values": { "v0": [1, 2] } }));
    for i in 1..=30 {
        let before = format!("v{}", i - 1);
        let both = json!([
            { "$value": before, "at": "/0" },
            { "$value": before, "at": "/1" },
        ]);
        shop.values.insert(
            format!("v{i}")
                .as_str()
                .into(),
            both,
        );
    }
    let last = first(json!({ "$value": "v30", "at": "/1" }));
    assert_eq!(resolved(&shop, &last), Ok(json!({ "n": 2 })));
}

#[test]
fn a_name_is_looked_up_by_its_kind() {
    let shop = document(shop());
    assert_eq!(
        why(resolved(&shop, &first(json!({ "$value": "rate" })))),
        "no value is called 'rate'"
    );
    assert_eq!(
        why(resolved(&shop, &first(expr("top")))),
        "no expression is called 'top'"
    );
}

#[test]
fn a_name_that_is_not_there_is_refused_wherever_it_is_named() {
    let mut shop = document(shop());
    assert_eq!(
        why(resolved(&shop, &priced(&["net"]))),
        "no expression is called 'net'"
    );
    shop.expressions
        .shift_remove("rate");
    assert_eq!(
        why(resolved(&shop, &priced(&["gross"]))),
        "`gross`: no expression is called 'rate'"
    );
}

#[test]
fn a_missing_name_is_said_with_the_name_that_asks_for_it() {
    let rate = json!({ "$value": "rate" });
    let shop = document(json!({ "values": { "clock": { "every": rate } } }));
    assert_eq!(
        why(resolved(&shop, &first(json!({ "$value": "clock" })))),
        "`clock`: no value is called 'rate'"
    );
    // what a node itself names is said without one
    assert_eq!(
        why(resolved(&shop, &first(rate))),
        "no value is called 'rate'"
    );
}

#[test]
fn an_expression_that_names_itself_is_refused_with_the_chain() {
    let mut shop = document(shop());
    shop.expressions
        .insert("rate".into(), expr("rate"));
    let why_of = |shop: &Document| why(resolved(shop, &priced(&["gross_total"])));
    assert_eq!(why_of(&shop), "`rate` uses `rate`");
    // through others, starting from the first name that repeats
    shop.expressions
        .insert("rate".into(), expr("net_total"));
    shop.expressions
        .insert("net_total".into(), expr("gross_total"));
    assert_eq!(
        why_of(&shop),
        "`gross_total` uses `net_total`, which uses `gross_total`"
    );
}

#[test]
fn values_and_expressions_that_name_each_other_in_a_ring_are_refused() {
    let mut shop = document(shop());
    let mut ring = |first: Value, second: Value| {
        shop.values
            .insert("first".into(), first);
        shop.values
            .insert("second".into(), second);
        shop.clone()
    };
    let values = ring(
        json!({ "$value": "second" }),
        json!([{ "$value": "first" }]),
    );
    assert_eq!(
        why(resolved(&values, &first(json!({ "$value": "first" })))),
        "`first` uses `second`, which uses `first`"
    );
    let mut both = ring(json!({ "hi": expr("is_low") }), json!(1));
    let low = json!({ "Literal": { "$value": "first" } });
    both.expressions
        .insert("is_low".into(), binary(col("price"), "Lt", low));
    assert_eq!(
        why(resolved(&both, &priced(&["is_low"]))),
        "`is_low` uses `first`, which uses `is_low`"
    );
}

#[test]
fn an_expression_with_no_reference_left_must_read_as_one() {
    let mut shop = document(shop());
    shop.expressions
        .insert("three".into(), json!(3));
    let why = why(resolved(&shop, &priced(&["three"])));
    assert!(why.starts_with("`three` is no expression: "), "{why}");
    // a node reads only the names it uses
    assert!(resolved(&shop, &priced(&["rate"])).is_ok());
}

#[test]
fn a_fault_of_a_name_is_at_the_arg_that_has_it() {
    let mut shop = document(shop());
    let at = |shop: &Document, out: &Node| {
        resolved(shop, out)
            .err()
            .map(|fault| (fault.stage, fault.node, fault.at))
    };
    let fault = |at: &str| Some((Stage::Args, None, Some(at.into())));
    // not at the place inside what the name stands for
    let missing = json!({ "exprs": [expr("gross"), alias(expr("nothing"), "x")] });
    let out = node("with_columns", missing, json!({}));
    assert_eq!(at(&shop, &out), fault("/exprs/1/Alias/0"));
    shop.expressions
        .shift_remove("rate");
    assert_eq!(at(&shop, &priced(&["gross"])), fault("/exprs/0"));
    let both = json!({ "exprs": [expr("first"), expr("second")] });
    assert_eq!(
        at(&shop, &node("with_columns", both, json!({}))),
        fault("/exprs/0")
    );
}
