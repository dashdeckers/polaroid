//! A number moved by notches as it is typed, and a value where anything may stand.

use polaroid_form::{Number, any, stepped};
use serde_json::{Value, json};

/// Returns `text` after `steps` notches in the number field of `schema`, or nothing.
fn notched(
    text: &str,
    steps: i64,
    schema: Value,
) -> String {
    stepped(text, steps, &Number::of(&schema)).unwrap_or_default()
}

#[test]
fn a_notch_is_one_of_the_last_digit_typed_and_the_number_keeps_its_digits() {
    let any = || json!({});
    assert_eq!(notched("2", 1, any()), "3");
    assert_eq!(notched("2.5", 1, any()), "2.6");
    assert_eq!(notched("0.25", -1, any()), "0.24");
    // a digit that comes to nought stays, so the next notch is as large as the last
    assert_eq!(notched("2.59", 1, any()), "2.60");
    assert_eq!(notched("2.60", 1, any()), "2.61");
    assert_eq!(notched("0.1", -1, any()), "0.0");
    assert_eq!(notched("-1", 3, any()), "2");
    // ten notches, as Shift makes of one, are ten of the same step
    assert_eq!(notched("2.5", 10, any()), "3.5");
}

#[test]
fn the_step_and_the_bounds_of_a_field_win_over_the_digits_typed() {
    let fine = || json!({ "type": "number", "multipleOf": 0.25, "minimum": 0, "maximum": 1 });
    assert_eq!(notched("0.5", 1, fine()), "0.75");
    assert_eq!(notched("0.75", 5, fine()), "1.00");
    assert_eq!(notched("0", -1, fine()), "0.00");
    let whole = || json!({ "type": "integer", "exclusiveMinimum": 0 });
    assert_eq!(notched("3", -10, whole()), "1");
}

#[test]
fn what_is_no_number_in_plain_digits_is_not_moved_and_a_whole_field_takes_no_point() {
    for text in [
        "", "abc", "1e5", "1.", ".5", "1.2.3", "--1", "true",
    ] {
        assert_eq!(notched(text, 1, json!({})), "", "{text}");
    }
    assert_eq!(notched("2.5", 1, json!({ "type": "integer" })), "");
    assert_eq!(notched(" 2 ", 1, json!({ "type": "integer" })), "3");
}

#[test]
fn where_anything_may_stand_what_is_typed_is_what_json_reads_and_else_text() {
    let read = [
        ("", Value::Null),
        ("3", json!(3)),
        ("3.0", json!(3.0)),
        ("1e2", json!(100.0)),
        ("true", json!(true)),
        ("null", Value::Null),
        ("[1, 2]", json!([1, 2])),
        ("03", json!("03")),
        ("abc", json!("abc")),
        (r#""3""#, json!("3")),
    ];
    for (text, value) in read {
        assert_eq!(any::read(text), value, "{text}");
    }
}

#[test]
fn a_value_is_written_as_it_is_typed_with_text_in_quotes_only_where_it_reads_otherwise() {
    let written = [
        (Value::Null, ""),
        (json!(3), "3"),
        (json!(3.0), "3.0"),
        (json!("abc"), "abc"),
        (json!("3"), r#""3""#),
        (json!("true"), r#""true""#),
        (json!(""), r#""""#),
        (json!(" 3"), r#"" 3""#),
    ];
    for (value, text) in written {
        assert_eq!(any::written(&value), text);
        // and what is written reads as the value again
        assert_eq!(any::read(text), value, "{text}");
    }
}

#[test]
fn a_value_says_what_it_was_read_as_and_turns_to_the_next_thing_its_characters_spell() {
    let kinds = [
        (json!(3), "int"),
        (json!(3.0), "float"),
        (json!("3"), "text"),
        (json!(true), "flag"),
        (json!([1]), "list"),
        (json!({}), "object"),
    ];
    for (value, kind) in kinds {
        assert_eq!(any::kind(&value), Some(kind));
    }
    assert_eq!(any::kind(&Value::Null), None);
    // 3, 3.0 and "3" come round, and so do a flag and its word
    let turns = [
        (json!(3), json!(3.0)),
        (json!(3.0), json!("3")),
        (json!("3"), json!(3)),
        (json!(2.5), json!("2.5")),
        (json!("2.5"), json!(2.5)),
        (json!(true), json!("true")),
        (json!("true"), json!(true)),
    ];
    for (value, next) in turns {
        assert_eq!(any::turned(&value), Some(next));
    }
    for alone in [
        json!("abc"),
        Value::Null,
        json!([1]),
    ] {
        assert_eq!(any::turned(&alone), None);
    }
}
