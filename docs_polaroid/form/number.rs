//! Numbers as a person types, drags and slides them, and as the file gets them.

use polaroid_form::{Number, nudged, read, slid};
use serde_json::{Number as Json, Value, json};

/// Returns the number field of `schema`.
fn field(schema: Value) -> Number {
    Number::of(&schema)
}

/// Returns a field of whole numbers with no bounds.
fn whole() -> Number {
    field(json!({ "type": "integer" }))
}

/// Returns a field of numbers with no bounds.
fn float() -> Number {
    field(json!({ "type": "number" }))
}

/// Returns what `text` writes in `number` as JSON text, or nothing where it is no number yet.
fn typed(
    text: &str,
    number: &Number,
) -> String {
    read(text, number).map_or(String::new(), |read| read.to_string())
}

/// Returns `began` after `steps` of a handle in `number`, as JSON text.
fn dragged(
    began: Value,
    steps: i64,
    number: &Number,
) -> String {
    let began = began
        .as_number()
        .cloned()
        .unwrap_or(Json::from(0));
    nudged(&began, steps, number).to_string()
}

#[test]
fn a_whole_number_is_read_to_its_last_digit_and_never_through_a_float() {
    let unsigned = field(json!({ "type": "integer", "minimum": 0 }));
    assert_eq!(
        typed("18446744073709551615", &unsigned),
        "18446744073709551615"
    );
    assert_eq!(
        typed("-9223372036854775808", &whole()),
        "-9223372036854775808"
    );
    // a whole number too large to be exact as a float is not written from text that is one
    assert_eq!(typed("1e20", &unsigned), "");
}

#[test]
fn a_whole_field_reads_a_whole_number_however_it_is_typed_and_no_fraction() {
    let read = |text| typed(text, &whole());
    assert_eq!(
        [
            read("6.0"),
            read("1."),
            read(" 900.00 "),
            read("1e3")
        ],
        ["6", "1", "900", "1000"]
    );
    assert_eq!([read("-0"), read("-0.0")], ["0", "0"]);
    assert_eq!(
        [
            read("1.5"),
            read("1,000"),
            read("1,5")
        ],
        ["", "", ""]
    );
    let why = "`1.5` is no whole number";
    assert_eq!(polaroid_form::read("1.5", &whole()), Err(why.to_owned()));
}

#[test]
fn a_float_field_writes_a_float_and_reads_a_comma_as_the_point() {
    let read = |text| typed(text, &float());
    assert_eq!(
        [
            read("1"),
            read("1,5"),
            read("1e3"),
            read("-0")
        ],
        ["1.0", "1.5", "1000.0", "0.0"]
    );
    assert_eq!([read("1,5,3"), read("1.5,3")], ["", ""]);
}

#[test]
fn text_that_is_no_number_yet_writes_nothing() {
    for text in [
        "", "-", ".", "1.e", "x", "inf", "NaN", "1e-400", "1e400",
    ] {
        assert_eq!(typed(text, &float()), "", "{text}");
        assert_eq!(typed(text, &whole()), "", "{text}");
    }
    let lost = "`1e-400` is too small to write";
    assert_eq!(read("1e-400", &float()), Err(lost.to_owned()));
    assert_eq!(read("x", &float()), Err("`x` is no number".to_owned()));
}

#[test]
fn a_number_past_a_bound_is_read_all_the_same_and_the_field_says_the_bound() {
    let percent = field(json!({ "type": "integer", "minimum": 0, "exclusiveMaximum": 100 }));
    assert_eq!(
        [
            typed("-1", &percent),
            typed("500", &percent)
        ],
        ["-1", "500"]
    );
    assert_eq!(percent.refuses(-1.0), Some("at least 0".to_owned()));
    assert_eq!(percent.refuses(100.0), Some("less than 100".to_owned()));
    assert_eq!(
        [
            percent.refuses(0.0),
            percent.refuses(99.0)
        ],
        [None, None]
    );
    let share = field(json!({ "type": "number", "exclusiveMinimum": 0, "maximum": 0.5 }));
    assert_eq!(share.refuses(0.0), Some("more than 0".to_owned()));
    assert_eq!(share.refuses(0.6), Some("at most 0.5".to_owned()));
}

#[test]
fn a_handle_on_a_whole_field_moves_by_whole_numbers_and_writes_whole_numbers() {
    let ten = field(json!({ "type": "integer", "minimum": 0, "maximum": 10 }));
    let up = nudged(&Json::from(5), 1, &ten);
    assert_eq!(nudged(&up, -1, &ten).to_string(), "5");
    // a number that is not whole goes to the whole number of the side it moves to
    assert_eq!(dragged(json!(5.0), 1, &ten), "6");
    assert_eq!(dragged(json!(2.5), 1, &ten), "3");
    assert_eq!(dragged(json!(2.5), -1, &ten), "2");
    assert_eq!(
        [
            dragged(json!(9), 5, &ten),
            dragged(json!(1), -5, &ten)
        ],
        ["10", "0"]
    );
    let above = field(json!({ "type": "integer", "exclusiveMinimum": 0 }));
    assert_eq!(dragged(json!(1), -1, &above), "1");
    let tens = field(json!({ "type": "integer", "multipleOf": 10 }));
    assert_eq!(dragged(json!(160), 2, &tens), "180");
}

#[test]
fn a_handle_on_a_float_moves_by_a_tenth_of_its_size_and_writes_what_a_person_reads() {
    assert_eq!(dragged(json!(0.95), 10, &float()), "1.05");
    assert_eq!(dragged(json!(0.002), 1, &float()), "0.0021");
    assert_eq!(dragged(json!(1e-16), 1, &float()), "1.1e-16");
    assert_eq!(dragged(json!(0.0), 3, &float()), "0.3");
    // through nought, and never a nought with a minus
    assert_eq!(dragged(json!(0.02), -26, &float()), "-0.006");
    assert_eq!(dragged(json!(0.02), -20, &float()), "0.0");
    assert_eq!(dragged(json!(5.5), 0, &float()), "5.5");
}

#[test]
fn a_handle_stops_at_a_bound_and_one_step_before_a_bound_that_is_out() {
    let small = field(json!({ "type": "number", "maximum": 0.05 }));
    assert_eq!(dragged(json!(0.0), 3, &small), "0.05");
    let least = field(json!({ "type": "number", "minimum": 0.015 }));
    assert_eq!(dragged(json!(0.1), -20, &least), "0.015");
    let open = field(json!({ "type": "number", "exclusiveMinimum": 0, "exclusiveMaximum": 1 }));
    assert_eq!(dragged(json!(0.5), -99, &open), "0.01");
    assert_eq!(dragged(json!(0.5), 99, &open), "0.99");
}

#[test]
fn a_slider_writes_a_number_on_its_step_between_its_bounds_and_whole_in_a_whole_field() {
    let fine = field(json!({ "type": "number", "minimum": 0, "maximum": 10, "multipleOf": 0.05 }));
    assert_eq!(slid(0.03, &fine).to_string(), "0.3");
    let unit = field(json!({ "type": "number", "minimum": 0, "maximum": 1, "multipleOf": 0.005 }));
    assert_eq!(slid(0.35, &unit).to_string(), "0.35");
    assert_eq!(
        [
            slid(0.0, &unit).to_string(),
            slid(1.0, &unit).to_string()
        ],
        ["0.0", "1.0"]
    );
    let ten = field(json!({ "type": "integer", "minimum": 0, "maximum": 10 }));
    assert_eq!(slid(0.46, &ten).to_string(), "5");
    // with no step, a thousandth of the way at the finest
    let plain = field(json!({ "type": "number", "minimum": 0, "maximum": 2 }));
    assert_eq!(slid(0.3333, &plain).to_string(), "0.67");
    let open = field(json!({ "type": "number", "exclusiveMinimum": 0, "exclusiveMaximum": 1 }));
    assert_eq!(
        [
            slid(0.0, &open).to_string(),
            slid(1.0, &open).to_string()
        ],
        ["0.01", "0.99"]
    );
}
