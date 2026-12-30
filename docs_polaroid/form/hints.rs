//! The marks a schema carries under `x-form`.

use polaroid_form::{Field, Look, fields};
use serde_json::{Value, json};

#[test]
fn a_field_says_where_it_stands_and_a_mark_the_walk_does_not_know_is_passed_over() {
    let look = |marks: Value| -> Look {
        let schema = json!({ "type": "integer", "x-form": marks });
        let form: Vec<Field> = fields(&json!({}), &schema, &json!(1), true);
        form[0].look.clone()
    };
    let marks = json!({
        "pinned": true,
        "group": "Size",
        "beside": true,
        "span": 4,
        "note": "In points.",
        "shiny": { "new": 1 },
    });
    let all = Look {
        is_pinned: true,
        group: Some("Size".to_owned()),
        is_beside: true,
        span: Some(4),
        note: Some("In points.".to_owned()),
        reads: None,
    };
    assert_eq!(look(marks), all);
    assert_eq!(look(json!({})), Look::default());
    // marks that do not read as marks are none
    assert_eq!(look(json!({ "pinned": "yes", "span": 4 })), Look::default());
}

#[test]
fn what_a_field_holds_names_the_columns_of_the_input_the_field_reads() {
    let schema = json!({ "type": "object", "properties": {
        "keys": { "type": "array", "items": { "type": "string" }, "x-form": { "reads": "left" } },
        "other": { "type": "string" },
    } });
    let form = fields(&json!({}), &schema, &json!({ "keys": ["a"] }), true);
    let reads: Vec<Option<&str>> = form
        .iter()
        .map(|field| {
            field
                .look
                .reads
                .as_deref()
        })
        .collect();
    assert_eq!(
        reads,
        [
            None,
            Some("left"),
            Some("left"),
            None
        ]
    );
}

#[test]
fn a_part_its_block_refuses_has_a_line_only_where_the_file_holds_a_value_there() {
    let schema = json!({ "type": "object", "properties": { "options": {
        "type": "object",
        "properties": { "dates": { "type": "boolean" }, "how": { "type": "string" } },
        "default": { "dates": false },
        "x-form": { "refused": ["dates"] },
    } } });
    let has_line = |value: Value| {
        fields(&json!({}), &schema, &value, true)
            .iter()
            .any(|field| field.at.as_str() == "/options/dates")
    };
    assert!(!has_line(json!({})));
    assert!(!has_line(json!({ "options": {} })));
    assert!(!has_line(json!({ "options": { "dates": null } })));
    assert!(has_line(json!({ "options": { "dates": true } })));
}
