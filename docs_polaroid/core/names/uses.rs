//! A use's `with`: it fills the holes of its group.

use polaroid_core::names::{Given, given, gives, resolve};
use polaroid_core::schema::expr_defs;
use polaroid_core::{Document, Fault, Group, Node, Stage};
use polars::prelude::NULL;
use serde_json::{Map, Value, json};

use super::{args_of, call, col, document, hole, lit, node, plain, shop, why};

/// Returns the use `u` of a group, with `with` as its `with`.
fn used(with: Value) -> Node {
    Node {
        id: "u".into(),
        ..node("g", json!({}), with)
    }
}

/// Returns what the use `u` gives, with `with` as its `with`.
fn given_by(with: Value) -> Given {
    given(plain(&document(shop())), &"u".into(), &used(with), None)
}

/// Returns a group that filters by `$keep` and keeps the first `$n` rows; `with` goes on the limit.
fn group(with: Value) -> Group {
    let keep = node(
        "filter",
        json!({ "predicates": [hole("keep", "")] }),
        json!({}),
    );
    let first = node("limit", json!({ "n": hole("n", "") }), with);
    Group {
        defaults: Map::new(),
        nodes: vec![keep, first],
    }
}

/// Resolves the args of `inner`, a node of a group, under the use that gives `above`.
fn under(
    inner: &Node,
    above: &Given,
) -> Result<Value, Fault> {
    let shop: Document = document(shop());
    resolve(
        plain(&shop),
        &inner.id,
        inner,
        &args_of(&inner.block),
        expr_defs(),
        Some(above),
    )
}

/// Returns the node of a group that keeps the first `$n` rows.
fn first_n() -> Node {
    node("limit", json!({ "n": hole("n", "") }), json!({}))
}

#[test]
fn a_use_gives_every_hole_without_a_default_may_give_one_with_a_default_and_nothing_else() {
    let gives = |with: Value| gives(&"g".into(), &group(json!({})), &given_by(with));
    let refused = |why: &str| Err(Fault::new(Stage::Args, why));
    assert_eq!(gives(json!({ "keep": col("ok"), "n": 2 })), Ok(()));
    let defaulted = Group {
        defaults: Map::from_iter([("n".to_owned(), json!(1))]),
        ..group(json!({}))
    };
    let may = |with: Value| polaroid_core::names::gives(&"g".into(), &defaulted, &given_by(with));
    assert_eq!(may(json!({ "keep": col("ok") })), Ok(()), "left out");
    assert_eq!(may(json!({ "keep": col("ok"), "n": 2 })), Ok(()), "given");
    // checked in this order: a missing hole, an extra entry, an entry that does not resolve
    let gone = json!({ "$value": "gone" });
    let wrong = json!({ "keep": gone, "tax": 1 });
    assert_eq!(gives(wrong), refused("`g` takes `n`, which is not given"));
    let wrong = json!({ "keep": gone, "tax": 1, "n": 2 });
    assert_eq!(gives(wrong), refused("`g` takes no `tax`"));
    let wrong = json!({ "keep": gone, "n": 2 });
    assert_eq!(gives(wrong), refused("`$keep`: no value is called 'gone'"));
}

#[test]
fn the_holes_of_a_group_are_those_its_nodes_leave_open_and_those_in_a_with() {
    let inner = group(json!({ "n": hole("most", "") }));
    let gives = |with: Value| gives(&"g".into(), &inner, &given_by(with));
    assert_eq!(gives(json!({ "keep": col("ok"), "most": 2 })), Ok(()));
    let why = "`g` takes `most`, which is not given";
    assert_eq!(
        gives(json!({ "keep": col("ok"), "n": 2 })),
        Err(Fault::new(Stage::Args, why))
    );
}

#[test]
fn a_node_takes_what_it_gives_itself_before_what_its_use_gives() {
    let above = given_by(json!({ "n": 5, "s": { "most": 7 } }));
    assert_eq!(under(&first_n(), &above), Ok(json!({ "n": 5 })));
    let own = node("limit", json!({ "n": hole("n", "") }), json!({ "n": 3 }));
    assert_eq!(under(&own, &above), Ok(json!({ "n": 3 })));
    // a hole reads its part of what the use gives
    let most = node("limit", json!({ "n": hole("s", "/most") }), json!({}));
    assert_eq!(under(&most, &above), Ok(json!({ "n": 7 })));
}

#[test]
fn a_hole_that_the_use_does_not_give_is_refused_with_the_use() {
    let none = given_by(json!({}));
    assert_eq!(why(under(&first_n(), &none)), "`$n` is not given by `u`");
    let faulty = given_by(json!({ "n": { "$value": "gone" } }));
    assert_eq!(
        why(under(&first_n(), &faulty)),
        "`$n`: what `u` gives is faulty"
    );
}

#[test]
fn a_hole_is_passed_on_to_a_use_inside_a_group() {
    let above = given_by(json!({ "x": 4 }));
    let inner = given(
        plain(&document(shop())),
        &"u".into(),
        &used(json!({ "n": hole("x", "") })),
        Some(&above),
    );
    assert_eq!(under(&first_n(), &inner), Ok(json!({ "n": 4 })));
}

#[test]
fn an_expression_that_a_use_gives_is_worked_out_and_its_fault_names_the_use() {
    let twice = given_by(json!({ "n": call("twice", json!({ "n": lit(3) })) }));
    assert_eq!(under(&first_n(), &twice), Ok(json!({ "n": 6 })));
    let word = given_by(json!({ "n": { "$expr": "word" } }));
    let why_of = why(under(&first_n(), &word));
    assert_eq!(why_of, "`$n`, given by `u`, is no number, which `n` takes");
}

#[test]
fn a_hole_given_null_is_given_and_is_null_where_it_stands() {
    let above = given_by(json!({ "x": null }));
    let at = |block: &str, args: Value| under(&node(block, args, json!({})), &above);
    let lifted = json!({ "exprs": [{ "Literal": hole("x", "") }] });
    assert_eq!(at("select", lifted), Ok(json!({ "exprs": [lit(NULL)] })));
    let plain = json!({ "ratio": hole("x", ""), "title": hole("x", "") });
    assert_eq!(
        at("label", plain),
        Ok(json!({ "ratio": null, "title": null }))
    );
    let bare = json!({ "predicates": [hole("x", "")] });
    assert_eq!(at("filter", bare), Ok(json!({ "predicates": [null] })));
    // a use that gives a hole null gives it
    let open = Group {
        defaults: Map::new(),
        nodes: vec![first_n()],
    };
    assert_eq!(
        gives(&"g".into(), &open, &given_by(json!({ "n": null }))),
        Ok(())
    );
}
