//! Holes filled with what they are given, as a file writes it.

use polaroid_core::names::fill;
use serde_json::{Map, Value, json};

use super::{binary, call, col, document, hole, lit, node, resolved, shop};

/// Returns `value` with its holes filled by `given`, or why it cannot be written.
fn filled(
    mut value: Value,
    given: Value,
) -> Result<Value, String> {
    let given: Map<String, Value> = given
        .as_object()
        .cloned()
        .unwrap_or_default();
    fill(&mut value, &given).map(|()| value)
}

#[test]
fn a_filled_hole_is_what_it_is_given_or_the_part_of_it_that_it_reads() {
    let args = json!({ "n": hole("n", ""), "k": [hole("band", "/lo")], "left": hole("open", "") });
    let given = json!({ "n": 5, "band": { "lo": 1, "hi": 9 } });
    let after = json!({ "n": 5, "k": [1], "left": hole("open", "") });
    assert_eq!(filled(args, given), Ok(after));
    // what a call gives is filled too, and the name it calls is left
    let twice = call("twice", json!({ "n": hole("n", "") }));
    assert_eq!(
        filled(twice, json!({ "n": 2 })),
        Ok(call("twice", json!({ "n": 2 })))
    );
    let missing = filled(hole("band", "/mid"), json!({ "band": { "lo": 1 } }));
    assert_eq!(missing, Err("there is no `$band.mid`".to_owned()));
}

#[test]
fn a_hole_given_a_name_becomes_that_name_reading_the_same_part() {
    let bands = json!({ "$value": "bands", "at": "/cheap" });
    let part = json!({ "$value": "bands", "at": "/cheap/hi" });
    assert_eq!(
        filled(hole("band", "/hi"), json!({ "band": bands })),
        Ok(part)
    );
    // a hole of the group above is passed on as it is
    let above = filled(hole("n", "/0"), json!({ "n": hole("n", "") }));
    assert_eq!(above, Ok(hole("n", "/0")));
    let keys = json!({ "$value": "bands", "part": "keys" });
    let why = "`$band[0]` reads a part of `@bands.keys`, which no name writes";
    assert_eq!(
        filled(hole("band", "/0"), json!({ "band": keys })),
        Err(why.to_owned())
    );
}

#[test]
fn a_hole_under_a_literal_is_filled_with_the_literal_of_a_value_or_the_name_it_is_given() {
    let lifted = json!({ "Literal": hole("y", "") });
    assert_eq!(filled(lifted.clone(), json!({ "y": 3 })), Ok(lit(3)));
    let named = json!({ "Literal": { "$value": "top" } });
    assert_eq!(
        filled(lifted.clone(), json!({ "y": { "$value": "top" } })),
        Ok(named)
    );
    let why = "`$y` is an expression, which is no literal";
    assert_eq!(
        filled(lifted, json!({ "y": col("price") })),
        Err(why.to_owned())
    );
}

#[test]
fn a_node_with_its_holes_filled_resolves_to_what_its_with_gave() {
    let file = document(shop());
    let sum = binary(
        hole("x", ""),
        "Plus",
        json!({ "Literal": hole("band", "/hi") }),
    );
    let args = json!({ "exprs": [sum, call("lifted", json!({ "x": hole("x", ""), "y": 1 }))] });
    let with = json!({ "x": col("price"), "band": { "$value": "bands", "at": "/cheap" } });
    let given = node("select", args.clone(), with.clone());
    let alone = node("select", filled(args, with).unwrap_or_default(), json!({}));
    assert!(resolved(&file, &given).is_ok());
    assert_eq!(resolved(&file, &alone), resolved(&file, &given));
}
