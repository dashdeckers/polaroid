//! The holes of a function: each takes the schema of its place, and a function is checked alone.

use polaroid_core::names::{holes, taken};
use polaroid_core::schema::expr_defs;
use polaroid_core::{Document, Fault, Stage};
use serde_json::{Value, json};

use super::{
    binary,
    call,
    col,
    document,
    expr,
    hole,
    lit,
    node,
    plain,
    resolved,
    rounded,
    shop,
    why,
};

/// Returns the schema of the hole `hole` of the function `name`.
fn schema(
    shop: &Document,
    name: &str,
    hole: &str,
) -> Value {
    holes(plain(shop), &name.into())
        .map(|holes| holes["properties"][hole].clone())
        .unwrap_or_default()
}

/// Returns the names of the holes of `name`, in the order they first appear.
fn names_of(
    shop: &Document,
    name: &str,
) -> Vec<String> {
    let holes = holes(plain(shop), &name.into()).unwrap_or_default();
    holes["properties"]
        .as_object()
        .into_iter()
        .flat_map(|properties| {
            properties
                .keys()
                .cloned()
        })
        .collect()
}

#[test]
fn the_holes_of_a_function_are_an_object_with_one_required_property_each() {
    let shop = document(shop());
    let expression = json!({ "$ref": "#/$defs/Expr" });
    let gross_of = json!({
        "type": "object",
        "properties": { "x": expression, "rate": expression },
        "required": ["x", "rate"],
    });
    assert_eq!(holes(plain(&shop), &"gross_of".into()), Ok(gross_of));
    // an expression without holes is an object with no properties
    let none = json!({ "type": "object", "properties": {}, "required": [] });
    assert_eq!(holes(plain(&shop), &"rate".into()), Ok(none));
}

#[test]
fn a_hole_takes_the_schema_of_its_place_in_polars_expression() {
    let shop = document(shop());
    let kind = |name: &str, hole: &str| schema(&shop, name, hole)["type"].clone();
    assert_eq!(names_of(&shop, "total_of"), ["column", "name"]);
    assert_eq!(kind("total_of", "column"), "string");
    assert_eq!(kind("total_of", "name"), "string");
    assert_eq!(kind("rounded", "places"), "integer");
    assert_eq!(kind("listed", "kept"), "boolean");
    // a hole that reads a part, or is under a literal, takes anything
    assert_eq!(schema(&shop, "in_band", "band"), json!({}));
    assert_eq!(schema(&shop, "lifted", "y"), json!({}));
    assert_eq!(names_of(&shop, "taxed"), ["x"]);
    assert_eq!(
        schema(&shop, "taxed", "x"),
        json!({ "$ref": "#/$defs/Expr" })
    );
}

#[test]
fn a_hole_in_two_places_of_one_kind_takes_both_schemas() {
    let mut shop = document(shop());
    let significant = json!({ "Function": {
        "input": [hole("x", "")],
        "function": { "RoundSF": { "digits": hole("places", "") } },
    } });
    let both = binary(
        rounded(hole("x", ""), hole("places", "")),
        "Plus",
        significant.clone(),
    );
    shop.expressions
        .insert("significant".into(), significant);
    shop.expressions
        .insert("both".into(), both);
    let decimals = schema(&shop, "rounded", "places");
    let digits = schema(&shop, "significant", "places");
    assert_eq!(digits["type"], "integer");
    assert_ne!(decimals, digits);
    let places = schema(&shop, "both", "places");
    assert_eq!(places, json!({ "allOf": [decimals, digits] }));
    let two = call("both", json!({ "x": col("price"), "places": "two" }));
    let out = node("select", json!({ "exprs": [two] }), json!({}));
    let why_of = "`both`: `places` is the text \"two\", where a number is taken";
    assert_eq!(why(resolved(&shop, &out)), why_of);
    // one schema twice is that schema
    assert_eq!(
        schema(&shop, "gross_of", "x"),
        json!({ "$ref": "#/$defs/Expr" })
    );
}

#[test]
fn a_hole_in_two_places_of_different_kinds_is_refused() {
    let mut shop = document(shop());
    let both = json!({ "Alias": [hole("x", ""), hole("x", "")] });
    shop.expressions
        .insert("both".into(), both);
    let why_of = "`$x` stands where an expression is taken, and where text";
    let fault = Fault {
        at: Some("/Alias/1".into()),
        ..Fault::new(Stage::Args, why_of)
    };
    assert_eq!(holes(plain(&shop), &"both".into()), Err(fault));
    // and so is every call of it
    let out = node(
        "select",
        json!({ "exprs": [call("both", json!({ "x": "price" }))] }),
        json!({}),
    );
    assert_eq!(why(resolved(&shop, &out)), why_of);
}

#[test]
fn taken_returns_what_each_hole_of_a_value_takes_also_where_the_check_refuses_it() {
    let shop = document(shop());
    let expression = json!({ "$ref": "#/$defs/Expr" });
    let taken = |value: &Value| taken(&shop, expr_defs(), &expression, value);
    let both = json!({ "Alias": [hole("x", ""), hole("x", "")] });
    // the name of the alias is refused, and what first stands after it takes anything
    let refused = binary(both, "Plus", hole("y", ""));
    let found = [
        ("x".to_owned(), expression.clone()),
        ("y".to_owned(), json!({})),
    ];
    assert_eq!(taken(&refused), found);
    let under = json!({ "Literal": hole("z", "") });
    assert_eq!(taken(&under), [("z".to_owned(), json!({}))]);
    assert_eq!(taken(&lit(2)), []);
}

#[test]
fn a_function_is_checked_alone_with_its_holes_left_open() {
    let mut shop = document(shop());
    for name in [
        "gross_of", "taxed", "in_band", "total_of", "twice", "rate",
    ] {
        assert_eq!(why(holes(plain(&shop), &name.into())), "", "{name}");
    }
    // also when what it gives a call is built on a hole
    let doubled = binary(hole("x", ""), "Multiply", lit(2));
    let twice_taxed = call("gross_of", json!({ "x": doubled, "rate": expr("rate") }));
    shop.expressions
        .insert("twice_taxed".into(), twice_taxed);
    assert_eq!(names_of(&shop, "twice_taxed"), ["x"]);
    assert_eq!(
        why(holes(plain(&shop), &"none".into())),
        "no expression is called 'none'"
    );
}

#[test]
fn a_function_alone_is_refused_for_a_missing_name_a_short_call_or_calling_itself() {
    let mut shop = document(shop());
    shop.expressions
        .shift_remove("rate");
    let at = holes(plain(&shop), &"taxed".into()).map_err(|fault| (fault.why, fault.at));
    let missing = "`taxed`: no expression is called 'rate'".to_owned();
    assert_eq!(at, Err((missing, Some("".into()))));
    let little = call("gross_of", json!({ "x": hole("x", "") }));
    shop.expressions
        .insert("taxed".into(), little);
    assert_eq!(
        why(holes(plain(&shop), &"taxed".into())),
        "`gross_of` takes `rate`, which is not given"
    );
    let itself = call("taxed", json!({ "x": hole("x", "") }));
    shop.expressions
        .insert("taxed".into(), itself);
    assert_eq!(
        why(holes(plain(&shop), &"taxed".into())),
        "`taxed` uses `taxed`"
    );
}
