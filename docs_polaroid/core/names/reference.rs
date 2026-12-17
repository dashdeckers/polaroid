//! A name as it is written: a reference, what it may have, and how it reads as text.

use polaroid_core::names::{self, Kind, holes_in, reference};
use serde_json::{Value, json};

use super::{alias, call, document, expr, hole, node, resolved, why};

/// Returns the kind, name, pointer and part that `reference` reads from `value`.
fn read(value: &Value) -> Option<(Kind, &str, &str, Option<&str>)> {
    reference(value).map(|read| (read.kind, read.name, read.at, read.part))
}

#[test]
fn a_reference_has_its_name_and_only_the_fields_its_kind_takes() {
    let value = json!({ "$value": "bands", "at": "/cheap/hi", "part": "keys" });
    assert_eq!(
        read(&value),
        Some((Kind::Value, "bands", "/cheap/hi", Some("keys")))
    );
    assert_eq!(
        read(&expr("gross")),
        Some((Kind::Expression, "gross", "", None))
    );
    assert_eq!(
        read(&hole("band", "/lo")),
        Some((Kind::Hole, "band", "/lo", None))
    );
    // a call carries what it gives each hole
    let called = call("twice", json!({ "n": 1 }));
    let with = reference(&called).and_then(|read| read.with);
    assert_eq!(with, called["with"].as_object());
}

#[test]
fn an_object_with_a_field_its_kind_does_not_take_is_no_reference() {
    for plain in [
        json!({ "$value": "bands", "more": 1 }),
        json!({ "$value": "bands", "at": 1 }),
        json!({ "$expr": "gross", "at": "/x" }),
        json!({ "$expr": "twice", "with": [1] }),
        json!({ "$arg": "n", "with": {} }),
        json!({ "$arg": "n", "part": "keys" }),
        json!({ "$value": 1 }),
        json!("bands"),
    ] {
        assert_eq!(read(&plain), None, "{plain}");
    }
}

#[test]
fn an_at_that_is_no_pointer_is_no_reference() {
    for plain in [
        json!({ "$value": "ladder", "at": "1" }),
        json!({ "$value": "bands", "at": "cheap/hi" }),
        json!({ "$arg": "x", "at": "0" }),
    ] {
        assert_eq!(read(&plain), None, "{plain}");
    }
    for at in ["", "/", "/cheap/hi"] {
        let named = json!({ "$value": "bands", "at": at });
        assert_eq!(read(&named).map(|(.., at, _)| at), Some(at), "{named}");
    }
}

#[test]
fn a_name_is_a_reference_bare_or_under_a_literal() {
    let bare = json!({ "$value": "bands", "at": "/cheap" });
    let under = json!({ "Literal": bare });
    assert_eq!(names::name(&bare), reference(&bare));
    assert_eq!(names::name(&under), reference(&bare));
    // a literal of anything else names nothing
    assert_eq!(
        names::name(&json!({ "Literal": { "Dyn": { "Int": 1 } } })),
        None
    );
}

#[test]
fn a_reference_reads_as_text_by_its_name_and_the_part_it_reads() {
    let text = |value: Value| {
        reference(&value)
            .map(|read| read.to_string())
            .unwrap_or_default()
    };
    assert_eq!(text(json!({ "$value": "bands" })), "@bands");
    assert_eq!(
        text(json!({ "$value": "bands", "at": "/cheap/hi" })),
        "@bands.cheap.hi"
    );
    assert_eq!(
        text(json!({ "$value": "ladder", "at": "/0/lo" })),
        "@ladder[0].lo"
    );
    assert_eq!(
        text(json!({ "$value": "bands", "part": "keys" })),
        "@bands.keys"
    );
    let values = json!({ "$value": "bands", "at": "/cheap", "part": "values" });
    assert_eq!(text(values), "@bands.cheap.values");
    // a slash in a key is escaped in the pointer, and written plainly in the text
    assert_eq!(
        text(json!({ "$value": "bands", "at": "/per~1kg" })),
        "@bands.per/kg"
    );
    assert_eq!(text(hole("band", "/lo")), "$band.lo");
    assert_eq!(text(call("twice", json!({ "n": 1 }))), "@twice");
}

#[test]
fn an_object_with_a_reference_key_that_is_no_reference_is_refused() {
    let half = json!({ "$value": "bands", "at": 1 });
    let out = node("select", json!({ "exprs": [half] }), json!({}));
    let refused = r#"{"$value":"bands","at":1} holds `$value`, and is no reference"#;
    assert_eq!(why(resolved(&document(json!({})), &out)), refused);
    // also inside an expression, and under a literal
    let inside = alias(json!({ "$expr": "gross", "more": 1 }), "x");
    let out = node("select", json!({ "exprs": [inside] }), json!({}));
    let refused = r#"{"$expr":"gross","more":1} holds `$expr`, and is no reference"#;
    assert_eq!(why(resolved(&document(json!({})), &out)), refused);
    let lifted = json!({ "Literal": { "$arg": "x", "part": "keys" } });
    let out = node("select", json!({ "exprs": [lifted] }), json!({}));
    let refused = r#"{"$arg":"x","part":"keys"} holds `$arg`, and is no reference"#;
    assert_eq!(why(resolved(&document(json!({})), &out)), refused);
}

#[test]
fn a_kernel_call_is_a_reference_with_inputs_and_kwargs_and_reads_as_its_name() {
    let call = json!({ "$kernel": "utils.agg_lists", "inputs": [], "kwargs": { "strict": true } });
    let read = reference(&call);
    assert_eq!(
        read.as_ref()
            .map(|read| read.kind),
        Some(Kind::Kernel)
    );
    assert_eq!(
        read.as_ref()
            .and_then(|read| read.kwargs),
        call.get("kwargs")
    );
    assert_eq!(
        read.map(|read| read.to_string()),
        Some("utils.agg_lists".to_owned())
    );
    for plain in [
        json!({ "$kernel": "utils.agg_lists", "inputs": {} }),
        json!({ "$kernel": "utils.agg_lists", "with": {} }),
        json!({ "$kernel": "utils.agg_lists", "at": "/x" }),
    ] {
        assert_eq!(reference(&plain), None, "{plain}");
    }
}

#[test]
fn a_kind_says_its_key_and_the_holes_in_a_value_are_named_once_for_each_place() {
    let keys = [
        Kind::Expression,
        Kind::Value,
        Kind::Hole,
        Kind::Kernel,
    ]
    .map(Kind::key);
    assert_eq!(
        keys,
        [
            "$expr", "$value", "$arg", "$kernel"
        ]
    );
    let call = json!({ "$expr": "clean", "with": { "most": { "$arg": "y" } } });
    let value = json!({ "a": { "$arg": "x" }, "b": [call, { "$arg": "x" }] });
    assert_eq!(holes_in(&value).collect::<Vec<_>>(), ["x", "y", "x"]);
}
