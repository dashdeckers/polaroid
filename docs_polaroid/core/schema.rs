//! Schemas: a JSON schema walked one key at a time, and Polars' own schema of an expression.

use polaroid_core::Pointer;
use polaroid_core::schema::{expr_defs, field, follow, is_expr, json_type, takes_null};
use serde_json::{Value, json};

/// Returns the schema at `at` in Polars' schema of an expression.
fn in_expr(at: &str) -> Option<Value> {
    let expr = json!({ "$ref": "#/$defs/Expr" });
    field(expr_defs(), &expr, &Pointer::from(at)).cloned()
}

#[test]
fn polars_own_schema_of_an_expression_is_among_the_defs_as_expr() {
    let expr = &expr_defs()["Expr"];
    let has_column = expr["oneOf"]
        .as_array()
        .into_iter()
        .flatten()
        .any(|case| case["properties"]["Column"].is_object());
    assert!(has_column, "{expr}");
}

#[test]
fn a_key_is_a_variant_a_property_or_an_item() {
    let expr = json!({ "$ref": "#/$defs/Expr" });
    assert_eq!(in_expr("/BinaryExpr/left"), Some(expr.clone()));
    assert_eq!(in_expr("/Function/input/0"), Some(expr));
    let name = in_expr("/Alias/1").map(|name| name["type"].clone());
    assert_eq!(name, Some(json!("string")));
}

#[test]
fn a_key_of_a_map_is_an_entry_and_a_pointer_that_leads_nowhere_has_no_schema() {
    let colours = json!({ "type": "object", "additionalProperties": { "type": "string" } });
    let fast = field(&Value::Null, &colours, &"/fast".into()).cloned();
    assert_eq!(fast, Some(json!({ "type": "string" })));
    assert_eq!(in_expr("/Nothing"), None);
    assert_eq!(in_expr("/BinaryExpr/middle"), None);
    assert_eq!(in_expr("/Function/input/first"), None);
}

#[test]
fn a_ref_and_a_nullable_are_followed_and_a_field_keeps_what_is_beside_its_ref() {
    let defs = json!({
        "Band": { "type": "object", "properties": { "lo": { "type": "number" } } },
        "Count": { "type": "integer" },
    });
    let schema = json!({ "type": "object", "properties": {
        "band": { "$ref": "#/$defs/Band" },
        "maybe": { "anyOf": [{ "$ref": "#/$defs/Band" }, { "type": "null" }] },
        "n": { "$ref": "#/$defs/Count", "minimum": 0 },
    } });
    let at = |at: &str| field(&defs, &schema, &at.into()).cloned();
    let number = Some(json!({ "type": "number" }));
    assert_eq!(at("/band/lo"), number);
    assert_eq!(at("/maybe/lo"), number);
    assert_eq!(
        at("/n"),
        Some(json!({ "$ref": "#/$defs/Count", "minimum": 0 }))
    );
}

#[test]
fn a_schema_says_whether_it_takes_an_expression_or_null_and_its_type_but_for_null() {
    let defs = expr_defs();
    let expr = json!({ "$ref": "#/$defs/Expr" });
    let maybe = json!({ "anyOf": [expr, { "type": "null" }] });
    assert!(is_expr(defs, &expr) && is_expr(defs, &maybe));
    assert!(!is_expr(defs, &json!({ "type": "string" })));
    assert!(is_expr(defs, &json!({ "allOf": [expr, maybe] })));
    assert!(takes_null(defs, &maybe) && !takes_null(defs, &expr));
    let whole = json!({ "type": ["integer", "null"] });
    assert!(takes_null(defs, &whole));
    assert_eq!(json_type(&whole), "integer");
    assert_eq!(json_type(&json!({ "type": "array" })), "array");
    assert_eq!(json_type(&json!({})), "");
    // a `$ref` is followed one step, and a schema without one is itself
    assert!(follow(defs, &expr)["oneOf"].is_array());
    assert_eq!(follow(defs, &whole), &whole);
}
