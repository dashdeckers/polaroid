//! A place of several kinds: any JSON, the arms of an `anyOf`, rows as a grid, an `allOf`.

use polaroid_form::{Control, Facts, Field, Format, Stands, fields};
use serde_json::{Value, json};

/// Returns the form of `value` under `schema`, whose defs hold a `Band`.
fn form(
    schema: Value,
    value: Value,
) -> Vec<Field> {
    let band = json!({
        "type": "object",
        "properties": { "lo": { "type": "number" } },
        "required": ["lo"],
    });
    fields(&json!({ "Band": band }), &schema, &value, &Facts::default())
}

/// Returns the control of what each field of `form` holds, by its pointer.
fn held(form: &[Field]) -> Vec<(&str, &Control)> {
    form.iter()
        .map(|field| (field.at.as_str(), field.control.held()))
        .collect()
}

/// Returns the labels of the kinds a field offers, and the one it holds.
fn kinds(field: &Field) -> (Vec<&str>, Option<usize>) {
    match &field.control {
        Control::Kind(kinds, held) => (
            kinds
                .iter()
                .map(|kind| kind.label.as_str())
                .collect(),
            held.as_ref()
                .map(|(at, _)| *at),
        ),
        _ => (Vec::new(), None),
    }
}

#[test]
fn a_place_that_takes_anything_offers_each_kind_and_is_laid_out_as_what_it_holds() {
    let value = json!({ "bands": [1, 2.5], "on": true, "name": "a" });
    let form = form(json!(true), value);
    let words = [
        "text",
        "whole number",
        "number",
        "flag",
        "list",
        "table",
    ];
    assert_eq!(kinds(&form[0]), (words.to_vec(), Some(5)));
    let Control::Kind(offered, _) = &form[0].control else {
        panic!("a place that takes anything offers kinds");
    };
    let starts: Vec<&Value> = offered
        .iter()
        .map(|kind| &kind.value)
        .collect();
    assert_eq!(json!(starts), json!(["", 0, 0.0, false, [], {}]));
    let held = held(&form);
    let places: Vec<&str> = held
        .iter()
        .map(|(at, _)| *at)
        .collect();
    assert_eq!(
        places,
        [
            "", "/bands", "/bands/0", "/bands/1", "/on", "/name"
        ]
    );
    assert_eq!(held[0].1, &Control::Map(Value::Null));
    assert_eq!(held[1].1, &Control::List(Value::Null));
    assert_eq!(held[4].1, &Control::Flag);
    assert_eq!(held[5].1, &Control::Text(Format::Line));
    // a number written whole is a whole number, and any other a number
    assert_eq!((kinds(&form[2]).1, kinds(&form[3]).1), (Some(1), Some(2)));
}

#[test]
fn a_place_that_holds_nothing_has_no_kind_yet_and_a_schema_that_leads_nowhere_is_json() {
    let form = form(json!({ "description": "anything" }), Value::Null);
    assert_eq!(kinds(&form[0]).1, None);
    assert_eq!(form[0].stands, Stands::Null);
    assert_eq!(
        form[0]
            .help
            .as_deref(),
        Some("anything")
    );
    let lost = self::form(json!({ "$ref": "#/$defs/Gone" }), json!(1));
    assert_eq!(lost[0].control, Control::Json);
}

#[test]
fn an_any_of_offers_each_arm_and_the_value_held_picks_the_arm_whose_fields_follow() {
    let schema = json!({ "anyOf": [
        { "$ref": "#/$defs/Band" },
        { "enum": ["all", "none"] },
        { "type": "string", "title": "a name", "description": "Of a band." },
        { "type": "null" },
    ] });
    let band = form(schema.clone(), json!({ "lo": 1.5 }));
    assert_eq!(kinds(&band[0]), (vec!["Band", "value", "a name"], Some(0)));
    assert!(band[0].may_be_null);
    assert_eq!(held(&band)[0].1, &Control::Object);
    assert_eq!(band[1].at.as_str(), "/lo");
    let Control::Kind(offered, _) = &band[0].control else {
        panic!("an `anyOf` offers kinds");
    };
    assert_eq!(offered[0].value, json!({ "lo": 0.0 }));
    assert_eq!(
        offered[2]
            .help
            .as_deref(),
        Some("Of a band.")
    );
    // the first arm that takes the value holds it: a choice its arm, any other text the text's
    let none = form(schema.clone(), json!("none"));
    assert_eq!(kinds(&none[0]).1, Some(1));
    assert!(matches!(
        none[0]
            .control
            .held(),
        Control::Choice(_)
    ));
    assert_eq!(kinds(&form(schema.clone(), json!("mine"))[0]).1, Some(2));
    assert_eq!(kinds(&form(schema, json!(7))[0]).1, None);
}

#[test]
fn two_or_more_rows_of_the_same_keys_and_plain_cells_are_a_grid_with_no_field_for_a_cell() {
    let grid = |rows: Value| {
        let form = form(json!({}), rows);
        (
            form[0]
                .control
                .held()
                .clone(),
            form.len(),
        )
    };
    let columns = Control::Grid(vec!["a".to_owned(), "b".to_owned()]);
    let rows = json!([{ "a": 1, "b": "x" }, { "b": null, "a": 2.5 }]);
    assert_eq!(grid(rows), (columns, 1));
    let list = Control::List(Value::Null);
    assert_eq!(grid(json!([{ "a": 1 }])).0, list);
    assert_eq!(grid(json!([{ "a": 1 }, { "b": 1 }])).0, list);
    assert_eq!(grid(json!([{ "a": 1 }, { "a": [1] }])).0, list);
    assert_eq!(grid(json!([{ "a": 1 }, 2])).0, list);
    // a list whose schema says what an item is stays a list
    let bands = json!({ "type": "array", "items": { "$ref": "#/$defs/Band" } });
    let form = form(bands, json!([{ "lo": 1 }, { "lo": 2 }]));
    assert_eq!(form[0].control, Control::List(json!({ "lo": 0.0 })));
}

#[test]
fn a_schema_in_several_parts_is_drawn_by_its_first() {
    let schema = json!({ "allOf": [
        { "type": "integer", "minimum": 0 },
        { "type": "integer", "maximum": 9 },
    ] });
    let form = form(schema, json!(3));
    let Control::Number(number) = &form[0].control else {
        panic!("the first part is a number");
    };
    assert_eq!(
        (
            number
                .least
                .map(|least| least.at),
            number.most
        ),
        (Some(0.0), None)
    );
}

#[test]
fn a_field_is_marked_where_its_schema_says_nothing_of_what_it_holds() {
    let schema = json!({
        "type": "object",
        "properties": { "any": { "description": "anything" }, "n": { "type": "integer" } },
    });
    let form = form(schema, json!({ "any": 3, "n": 3 }));
    let marked: Vec<(&str, bool)> = form
        .iter()
        .map(|field| (field.at.as_str(), field.is_any))
        .collect();
    assert_eq!(
        marked,
        [
            ("", false),
            ("/any", true),
            ("/n", false)
        ]
    );
}
