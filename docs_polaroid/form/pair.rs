//! A pair of numbers on one slider.

use polaroid_form::{Control, Facts, fields};
use serde_json::{Value, json};

/// Returns the control of a tuple of the parts `low` and `high`, and how many fields its form has.
fn tuple(
    low: Value,
    high: Value,
) -> (Control, usize) {
    let schema = json!({ "type": "array", "prefixItems": [low, high] });
    let form = fields(&json!({}), &schema, &json!([1, 2]), &Facts::default());
    (
        form[0]
            .control
            .clone(),
        form.len(),
    )
}

#[test]
fn two_numbers_alike_with_both_bounds_are_a_pair_on_one_slider_with_no_field_for_a_part() {
    let share = json!({ "type": "number", "minimum": 0, "maximum": 1, "multipleOf": 0.05 });
    let (Control::Pair(track, stops), 1) = tuple(share.clone(), share.clone()) else {
        panic!("two shares are a pair, drawn as one field");
    };
    let ends = (
        track
            .least
            .map(|least| least.at),
        track
            .most
            .map(|most| most.at),
    );
    assert_eq!(
        (ends, track.step, track.is_whole),
        ((Some(0.0), Some(1.0)), Some(0.05), false)
    );
    assert_eq!(stops, []);
    // a part with one bound, or parts that differ, are a tuple of two fields
    let open = json!({ "type": "number", "minimum": 0 });
    assert_eq!(tuple(open.clone(), open.clone()), (Control::Tuple, 3));
    assert_eq!(tuple(share.clone(), open).0, Control::Tuple);
    assert_eq!(tuple(share, json!({ "type": "string" })).0, Control::Tuple);
}

#[test]
fn two_parts_that_allow_the_same_few_numbers_are_a_pair_that_stops_only_at_those() {
    let decades = json!({ "enum": [1, 10, 100] });
    let (Control::Pair(track, stops), 1) = tuple(decades.clone(), decades.clone()) else {
        panic!("two parts over the same numbers are a pair");
    };
    assert_eq!(json!(stops), json!([1, 10, 100]));
    let ends = (
        track
            .least
            .map(|least| least.at),
        track
            .most
            .map(|most| most.at),
    );
    assert_eq!((ends, track.is_whole), ((Some(1.0), Some(100.0)), true));
    let words = json!({ "enum": [1, "many"] });
    assert_eq!(tuple(words.clone(), words).0, Control::Tuple);
    assert_eq!(tuple(decades, json!({ "enum": [1, 10] })).0, Control::Tuple);
}
