//! The marks a schema carries under `x-form`, and what the facts of the data make of them.

use polaroid_form::{Bound, Control, Facts, Field, Format, Look, fields};
use polars::prelude::{DataType, Schema};
use serde_json::{Value, json};

/// Returns the schema of a block whose fields carry every mark.
fn schema() -> Value {
    let column = json!({ "column": { "of": "frame", "kind": "number", "apart": true } });
    json!({ "type": "object", "properties": {
        "column": { "type": "string", "x-form": column },
        "other": { "type": "string", "x-form": column },
        "label": { "type": "array", "items": { "type": "string" }, "x-form": {
            "column": { "of": "frame" },
        } },
        "range": {
            "type": "array",
            "prefixItems": [{ "type": "number" }, { "type": "number" }],
            "x-form": { "extent": "/column" },
        },
        "least": { "type": "number", "x-form": { "extent": "/other" } },
        "values": { "type": "array", "items": {}, "x-form": { "values": "/column" } },
        "one": { "x-form": { "values": "/column" } },
        "names": {
            "type": "object",
            "additionalProperties": { "type": "string" },
            "x-form": { "keys": { "columns": "frame" } },
        },
        "lost": { "type": "string", "x-form": { "values": "/nowhere", "extent": "/names" } },
    } })
}

/// Returns what a form is told once the input is checked and a run has told of its columns.
fn facts() -> Facts {
    let mut columns = Schema::default();
    columns.with_column("a".into(), DataType::Int64);
    columns.with_column("b".into(), DataType::Float64);
    columns.with_column("name".into(), DataType::String);
    let of = |column: &str| ("frame".to_owned(), column.to_owned());
    Facts {
        columns: [("frame".to_owned(), columns)].into(),
        values: [(of("a"), vec![json!(1), json!(2), json!("x")])].into(),
        extents: [
            (of("a"), (1.0, 3.0)),
            (of("b"), (0.5, 9.5)),
        ]
        .into(),
    }
}

/// Returns the control of the field `key` of the block's form for `args`, told `facts`.
fn control(
    key: &str,
    args: Value,
    facts: &Facts,
) -> Control {
    fields(&json!({}), &schema(), &args, facts)
        .into_iter()
        .find(|field| field.label == key)
        .map_or(Control::Json, |field| field.control)
}

/// Returns each choice a control offers as its label, with a `-` after one that is greyed.
fn offered(control: &Control) -> Vec<String> {
    match control {
        Control::Choice(choices) | Control::Ticks(choices) => choices
            .iter()
            .map(|choice| match choice.is_greyed {
                true => format!("{}-", choice.label),
                false => choice.label.clone(),
            })
            .collect(),
        _ => Vec::new(),
    }
}

#[test]
fn until_the_data_is_known_every_mark_leaves_the_control_its_schema_gives() {
    let none = Facts::default();
    let args = json!({ "column": "a" });
    assert_eq!(
        control("column", args.clone(), &none),
        Control::Text(Format::Line)
    );
    assert_eq!(control("range", args.clone(), &none), Control::Tuple);
    assert_eq!(
        control("values", args.clone(), &none),
        Control::List(Value::Null)
    );
    assert_eq!(
        control("names", args.clone(), &none),
        Control::Map(json!(""))
    );
    // a mark that points at no field that picks a column is passed over, whatever is known
    assert_eq!(control("lost", args, &facts()), Control::Text(Format::Line));
}

#[test]
fn a_column_is_picked_among_those_of_its_input_greyed_where_of_another_kind_or_held_apart() {
    let facts = facts();
    let column = control("column", json!({ "other": "b" }), &facts);
    assert_eq!(offered(&column), ["a", "b-", "name-"]);
    let Control::Choice(choices) = &column else {
        panic!("a column is a choice");
    };
    assert_eq!(
        (
            &choices[0].value,
            choices[0]
                .help
                .as_deref()
        ),
        (&json!("a"), Some("i64"))
    );
    // the field itself holds `a`, which only the other field's pick greys
    let args = json!({ "column": "a", "other": "b" });
    assert_eq!(
        offered(&control("column", args.clone(), &facts)),
        ["a", "b-", "name-"]
    );
    assert_eq!(
        offered(&control("other", args.clone(), &facts)),
        ["a-", "b", "name-"]
    );
    // a list of columns is ticks, and a mark of no kind greys none
    let label = control("label", args, &facts);
    assert!(matches!(label, Control::Ticks(_)));
    assert_eq!(offered(&label), ["a", "b", "name"]);
}

#[test]
fn the_values_of_the_column_another_field_holds_are_a_choice_or_ticks_once_it_holds_one() {
    let facts = facts();
    let held = json!({ "column": "a" });
    let values = control("values", held.clone(), &facts);
    assert!(matches!(values, Control::Ticks(_)));
    assert_eq!(offered(&values), ["1", "2", "x"]);
    let one = control("one", held, &facts);
    assert!(matches!(one, Control::Choice(_)));
    assert_eq!(offered(&one), ["1", "2", "x"]);
    assert_eq!(
        control("one", json!({}), &facts),
        Control::Waits("/column".into())
    );
    // a column no run has told of yet leaves the control as it is
    let untold = control("values", json!({ "column": "b" }), &facts);
    assert_eq!(untold, Control::List(Value::Null));
}

#[test]
fn the_least_and_most_of_a_column_bound_a_number_and_make_a_tuple_of_two_a_pair() {
    let facts = facts();
    let args = json!({ "column": "a", "other": "b" });
    let ends = |least, most| {
        let bound = |at| Some(Bound { at, is_out: false });
        (bound(least), bound(most))
    };
    let Control::Pair(track, stops) = control("range", args.clone(), &facts) else {
        panic!("a tuple of two with an extent is a pair");
    };
    // a whole column is slid on whole steps, though the field takes any number
    assert_eq!((track.least, track.most), ends(1.0, 3.0));
    assert_eq!(
        (track.step, track.is_whole, stops.len()),
        (Some(1.0), false, 0)
    );
    let Control::Number(least) = control("least", args, &facts) else {
        panic!("a number with an extent is a number");
    };
    assert_eq!((least.least, least.most), ends(0.5, 9.5));
    assert_eq!(least.step, None);
    assert_eq!(control("range", json!({}), &facts), Control::Tuple);
}

#[test]
fn a_map_keyed_by_columns_has_a_line_for_each_column_and_for_each_key_it_holds_besides() {
    let args = json!({ "names": { "b": "width", "gone": "x" } });
    let form = fields(&json!({}), &schema(), &args, &facts());
    let lines: Vec<(&str, bool)> = form
        .iter()
        .filter(|field| {
            field
                .at
                .as_str()
                .starts_with("/names/")
        })
        .map(|field| {
            (
                field.label.as_str(),
                field.stands == polaroid_form::Stands::Given,
            )
        })
        .collect();
    let all = [
        ("a", false),
        ("b", true),
        ("name", false),
        ("gone", true),
    ];
    assert_eq!(lines, all);
    let keys = ["a", "b", "name"].map(str::to_owned);
    assert_eq!(
        control("names", args, &facts()),
        Control::Keyed(keys.to_vec())
    );
}

#[test]
fn a_field_says_where_it_stands_and_a_mark_the_walk_does_not_know_is_passed_over() {
    let look = |marks: Value| -> Look {
        let schema = json!({ "type": "integer", "x-form": marks });
        let form: Vec<Field> = fields(&json!({}), &schema, &json!(1), &Facts::default());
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
    };
    assert_eq!(look(marks), all);
    assert_eq!(look(json!({})), Look::default());
    // marks that do not read as marks are none
    assert_eq!(look(json!({ "pinned": "yes", "span": 4 })), Look::default());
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
        fields(&json!({}), &schema, &value, &Facts::default())
            .iter()
            .any(|field| field.at.as_str() == "/options/dates")
    };
    assert!(!has_line(json!({})));
    assert!(!has_line(json!({ "options": {} })));
    assert!(!has_line(json!({ "options": { "dates": null } })));
    assert!(has_line(json!({ "options": { "dates": true } })));
}
