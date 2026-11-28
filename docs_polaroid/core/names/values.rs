//! Values: plain JSON by name, put bare where args name it and never worked out.

use serde_json::{Value, json};

use super::{alias, binary, col, document, first, node, resolved, shop, why};

#[test]
fn a_value_is_put_bare_where_args_name_it() {
    let shop = document(shop());
    let top = resolved(&shop, &first(json!({ "$value": "top" })));
    assert_eq!(top, Ok(json!({ "n": 2 })));
    // a list of expressions is a value like any other
    let dearest = node(
        "top_k",
        json!({ "k": 1, "by": { "$value": "by_price" } }),
        json!({}),
    );
    let by = resolved(&shop, &dearest).map(|args| args["by"].clone());
    assert_eq!(by, Ok(json!([col("price")])));
}

#[test]
fn a_value_may_name_values_and_expressions_which_are_resolved_in_it() {
    let shop = document(shop());
    let most = resolved(&shop, &first(json!({ "$value": "most" })));
    assert_eq!(most, Ok(json!({ "n": 2 })));
    let shown = node(
        "select",
        json!({ "exprs": { "$value": "shown" } }),
        json!({}),
    );
    let read = resolved(&shop, &shown);
    let discounted = alias(binary(col("price"), "Multiply", col("rate")), "discounted");
    assert_eq!(read, Ok(json!({ "exprs": [discounted, col("price")] })));
}

#[test]
fn a_value_is_no_expression_and_is_not_worked_out() {
    let shop = document(shop());
    // a text where a number is taken is left for the block to refuse
    let label = resolved(&shop, &first(json!({ "$value": "label" })));
    assert_eq!(label, Ok(json!({ "n": "cost" })));
    // a text at a plain place in an expression is put there as it is
    let renamed = alias(col("price"), "");
    let mut out = node("select", json!({ "exprs": [renamed] }), json!({}));
    out.args["exprs"][0]["Alias"][1] = json!({ "$value": "label" });
    let read = resolved(&shop, &out).map(|args| args["exprs"][0].clone());
    assert_eq!(read, Ok(alias(col("price"), "cost")));
}

#[test]
fn at_and_part_are_read_last_once_the_value_is_resolved() {
    let shop = document(shop());
    let read = |named: Value| resolved(&shop, &first(named)).map(|args| args["n"].clone());
    assert_eq!(
        read(json!({ "$value": "bands", "at": "/cheap/hi" })),
        Ok(json!(10))
    );
    let keys = json!({ "$value": "bands", "at": "/cheap", "part": "keys" });
    assert_eq!(read(keys), Ok(json!(["lo", "hi"])));
    let values = json!({ "$value": "discount", "part": "values" });
    assert_eq!(read(values), Ok(json!([0.0, 0.05])));
    // a part of a value that names another is read from the resolved value
    assert_eq!(
        read(json!({ "$value": "shown", "at": "/1" })),
        Ok(col("price"))
    );
}

#[test]
fn a_value_or_a_part_that_is_not_there_is_refused_by_name() {
    let shop = document(shop());
    let refused = |named: Value| why(resolved(&shop, &first(named)));
    assert_eq!(
        refused(json!({ "$value": "none" })),
        "no value is called 'none'"
    );
    let top = json!({ "$value": "bands", "at": "/cheap/top" });
    assert_eq!(refused(top), "there is no `@bands.cheap.top`");
    let third = json!({ "$value": "ladder", "at": "/2" });
    assert_eq!(refused(third), "there is no `@ladder[2]`");
    let keyed = json!({ "$value": "ladder", "at": "/lo" });
    assert_eq!(
        refused(keyed),
        "`@ladder` is a list: name a row, as `@ladder[0]`"
    );
    let keys = json!({ "$value": "home", "part": "keys" });
    assert_eq!(
        refused(keys),
        "there is no `@home.keys`: an object alone has those"
    );
    let names = json!({ "$value": "discount", "part": "names" });
    assert_eq!(
        refused(names),
        "`@discount` has its `keys` and its `values`, but no `names`"
    );
}
