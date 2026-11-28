//! Calls: a call of a function gives each of its holes what is put in that hole's place.

use polaroid_core::Fault;
use serde_json::{Value, json};

use super::{alias, binary, call, col, document, expr, hole, lit, node, resolved, shop, why};

/// Returns the column `out` that `expr` resolves to among the shop's names.
fn column(expr: Value) -> Result<Value, Fault> {
    let out = node(
        "with_columns",
        json!({ "exprs": [alias(expr, "out")] }),
        json!({}),
    );
    resolved(&document(shop()), &out).map(|args| args["exprs"][0]["Alias"][0].clone())
}

#[test]
fn a_call_gives_each_hole_of_a_function_what_is_put_in_its_place() {
    let gross = call("gross_of", json!({ "x": col("price"), "rate": lit(0.19) }));
    let filled = binary(col("price"), "Multiply", binary(lit(1), "Plus", lit(0.19)));
    assert_eq!(column(gross), Ok(filled));
}

#[test]
fn what_a_call_gives_is_resolved_where_the_call_is() {
    let right = |read: Value| read["BinaryExpr"]["right"]["BinaryExpr"]["right"].clone();
    // a named expression, and a part of a value as a literal
    let by_name = call(
        "gross_of",
        json!({ "x": col("price"), "rate": expr("rate") }),
    );
    assert_eq!(column(by_name).map(right), Ok(lit(0.19)));
    let french = json!({ "Literal": { "$value": "rates", "at": "/FR" } });
    let by_value = call("gross_of", json!({ "x": col("price"), "rate": french }));
    assert_eq!(column(by_value).map(right), Ok(lit(0.2)));
    // and a call, whose own holes are filled first
    let twice = call("twice", json!({ "n": col("price") }));
    let of_call = call("gross_of", json!({ "x": twice, "rate": expr("rate") }));
    let x = column(of_call).map(|read| read["BinaryExpr"]["left"].clone());
    assert_eq!(x, Ok(binary(col("price"), "Multiply", lit(2))));
}

#[test]
fn a_function_passes_its_holes_on_to_the_functions_it_calls() {
    let taxed = column(call("taxed", json!({ "x": col("price") })));
    assert_eq!(
        taxed.map(|read| read["BinaryExpr"]["left"].clone()),
        Ok(col("price"))
    );
}

#[test]
fn a_hole_may_be_at_a_plain_place_such_as_a_column_name_or_an_alias() {
    let total = call(
        "total_of",
        json!({ "column": "shipping", "name": "shipping_total" }),
    );
    let out = node("with_columns", json!({ "exprs": [total] }), json!({}));
    let read = resolved(&document(shop()), &out).map(|args| args["exprs"][0]["Alias"].clone());
    let shipping = binary(col("shipping"), "Multiply", col("quantity"));
    assert_eq!(read, Ok(json!([shipping, "shipping_total"])));
}

#[test]
fn a_call_that_gives_too_little_or_too_much_is_refused() {
    let refused = |expr: Value| why(column(expr));
    let little = call("gross_of", json!({ "x": col("price") }));
    assert_eq!(
        refused(little),
        "`gross_of` takes `rate`, which is not given"
    );
    let much = call("twice", json!({ "n": col("price"), "times": lit(3) }));
    assert_eq!(refused(much), "`twice` takes no `times`");
    // a function named without `with` gives nothing, also inside what a call gives
    assert_eq!(
        refused(expr("twice")),
        "`twice` takes `n`, which is not given"
    );
    let inner = call("twice", json!({ "n": expr("twice") }));
    assert_eq!(refused(inner), "`twice` takes `n`, which is not given");
}

#[test]
fn a_call_that_gives_a_hole_the_wrong_kind_is_refused() {
    let refused = |expr: Value| why(column(expr));
    let text = call("gross_of", json!({ "x": "price", "rate": expr("rate") }));
    let why = "`gross_of`: `x` is the text \"price\", where an expression is taken";
    assert_eq!(refused(text), why);
    let number = call("total_of", json!({ "column": "price", "name": 1 }));
    assert_eq!(
        refused(number),
        "`total_of`: `name` is the number 1, where text is taken"
    );
    let places = call("rounded", json!({ "x": col("price"), "places": "two" }));
    let why = "`rounded`: `places` is the text \"two\", where a number is taken";
    assert_eq!(refused(places), why);
}

#[test]
fn a_part_that_the_given_value_does_not_have_is_refused_by_the_hole() {
    let band = |band: Value| {
        why(column(call(
            "in_band",
            json!({ "x": col("price"), "band": band }),
        )))
    };
    assert_eq!(band(json!({ "lo": 0 })), "there is no `$band.hi`");
    let ladder = json!({ "$value": "ladder" });
    assert_eq!(band(ladder), "`$band` is a list: name a row, as `$band[0]`");
}

#[test]
fn a_function_that_calls_itself_is_refused_with_the_chain() {
    let mut shop = document(shop());
    let twice = call("twice", json!({ "n": col("price") }));
    let out = node("with_columns", json!({ "exprs": [twice] }), json!({}));
    let twice = call("twice", json!({ "n": hole("n", "") }));
    shop.expressions
        .insert("twice".into(), twice);
    assert_eq!(why(resolved(&shop, &out)), "`twice` uses `twice`");
    // through another, and through what a call gives
    let taxed = call("taxed", json!({ "x": hole("n", "") }));
    shop.expressions
        .insert("twice".into(), taxed);
    let gross_of = binary(
        hole("x", ""),
        "Plus",
        call("twice", json!({ "n": hole("rate", "") })),
    );
    shop.expressions
        .insert("gross_of".into(), gross_of);
    let why = "`twice` uses `taxed`, which uses `gross_of`, which uses `twice`";
    assert_eq!(super::why(resolved(&shop, &out)), why);
}
