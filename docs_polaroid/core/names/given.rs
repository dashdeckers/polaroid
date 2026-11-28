//! A node's `with`: it fills the holes of the node's args.

use polaroid_core::{Document, Fault, Node, Stage};
use serde_json::{Value, json};

use super::{alias, binary, call, col, document, expr, hole, lit, node, resolved, shop, why};

/// Returns the shop with a value for the left branch; its nodes each read a part.
fn branches() -> Document {
    let mut shop = document(shop());
    let left = json!({ "most": 10, "directory": "out/left" });
    shop.values
        .insert("left".into(), left);
    shop
}

/// Returns a node that keeps as many rows as `$s` has at `/most`, with `with` as its `with`.
fn top(with: Value) -> Node {
    node("limit", json!({ "n": hole("s", "/most") }), with)
}

/// Returns a fault at stage `Args` at the arg `/n`.
fn at_n(why: &str) -> Result<Value, Fault> {
    Err(Fault {
        at: Some("/n".into()),
        ..Fault::new(Stage::Args, why)
    })
}

#[test]
fn the_with_of_a_node_fills_its_holes_and_each_hole_reads_its_part() {
    let shop = branches();
    let read = resolved(&shop, &top(json!({ "s": { "$value": "left" } })));
    assert_eq!(read, Ok(json!({ "n": 10 })));
    let written = resolved(&shop, &top(json!({ "s": { "most": 3 } })));
    assert_eq!(written, Ok(json!({ "n": 3 })));
}

#[test]
fn a_hole_that_nothing_gives_is_refused() {
    let mut shop = branches();
    assert_eq!(why(resolved(&shop, &top(json!({})))), "`$s` is not given");
    // a value is not a function, even when a function names it
    shop.values
        .insert("open".into(), hole("n", ""));
    let twice = call("twice", json!({ "n": { "$value": "open" } }));
    let out = node("select", json!({ "exprs": [twice] }), json!({}));
    assert_eq!(
        why(resolved(&shop, &out)),
        "`$n` is a hole, and stands in no function or group"
    );
}

#[test]
fn an_entry_of_a_with_that_no_hole_reads_is_refused_first_and_with_no_pointer() {
    let more = top(json!({ "s": { "most": 3 }, "tax": 1 }));
    let no_tax = Err(Fault::new(Stage::Args, "`out` takes no `tax`"));
    assert_eq!(resolved(&branches(), &more), no_tax);
    // even before a fault in the args
    let mut gone = more;
    gone.args["other"] = expr("gone");
    assert_eq!(resolved(&branches(), &gone), no_tax);
}

#[test]
fn what_a_with_gives_that_does_not_resolve_is_a_fault_at_the_hole_that_reads_it() {
    let gone = top(json!({ "s": { "$value": "gone" } }));
    assert_eq!(
        resolved(&branches(), &gone),
        at_n("`$s`: no value is called 'gone'")
    );
    // a hole in the `with` of a node of the file belongs to nothing
    let open = top(json!({ "s": hole("x", "") }));
    let why = "`$s`: `$x` is a hole, and stands in no function or group";
    assert_eq!(resolved(&branches(), &open), at_n(why));
}

#[test]
fn a_node_passes_what_it_is_given_on_to_a_function_and_under_a_literal() {
    let shop = branches();
    let rate = json!({ "Literal": hole("s", "/rate") });
    let gross = call("gross_of", json!({ "x": hole("s", "/x"), "rate": rate }));
    let mut out = node(
        "with_columns",
        json!({ "exprs": [alias(gross, "out")] }),
        json!({ "s": { "x": col("price"), "rate": 0.19 } }),
    );
    let filled = binary(col("price"), "Multiply", binary(lit(1), "Plus", lit(0.19)));
    let read = resolved(&shop, &out).map(|args| args["exprs"][0].clone());
    assert_eq!(read, Ok(alias(filled, "out")));
    // a hole of the node does not reach into the function: `gross_of` has its own `rate`
    out.with
        .insert("rate".to_owned(), json!(0.5));
    assert_eq!(why(resolved(&shop, &out)), "`out` takes no `rate`");
}
