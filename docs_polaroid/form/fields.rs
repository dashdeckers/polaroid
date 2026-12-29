//! The walk over a schema and a value, on the forms of the built-in blocks and on a few of its own.

use std::sync::LazyLock;

use polaroid_builtins::blocks;
use polaroid_core::Registry;
use polaroid_form::{Choice, Control, Facts, Field, Format, Look, Stands, fields, picked};
use serde_json::{Value, json};

/// The registry of the built-in blocks, made once.
static BUILT_IN: LazyLock<Registry> = LazyLock::new(|| Registry::new(blocks()));

/// Returns the form of the built-in block `name` for `args`.
fn form(
    name: &str,
    args: Value,
) -> Vec<Field> {
    let schema = BUILT_IN
        .schema(name)
        .cloned()
        .unwrap_or_default();
    fields(BUILT_IN.defs(), &schema, &args, &Facts::default())
}

/// Returns the form of `value` under a schema that brings no defs.
fn plain(
    schema: Value,
    value: Value,
) -> Vec<Field> {
    fields(&json!({}), &schema, &value, &Facts::default())
}

/// Returns the field at `at`, or a field of nothing where the form has none there.
fn at(
    form: &[Field],
    at: &str,
) -> Field {
    let none = Field {
        at: "/none".into(),
        label: String::new(),
        help: None,
        control: Control::Json,
        stands: Stands::Missing,
        whole: None,
        may_be_null: false,
        start: Value::Null,
        is_expr: false,
        is_any: false,
        look: Look::default(),
    };
    form.iter()
        .find(|field| field.at.as_str() == at)
        .cloned()
        .unwrap_or(none)
}

/// Returns the pointer of each field of `form`, in its order.
fn places(form: &[Field]) -> Vec<&str> {
    form.iter()
        .map(|field| field.at.as_str())
        .collect()
}

/// Returns the labels of the choices a control offers.
fn offered(control: &Control) -> Vec<&str> {
    let choices: &[Choice] = match control {
        Control::Choice(choices) | Control::Variant(choices) | Control::Ticks(choices) => choices,
        Control::Kind(kinds, _) => kinds,
        _ => &[],
    };
    choices
        .iter()
        .map(|choice| {
            choice
                .label
                .as_str()
        })
        .collect()
}

#[test]
fn a_form_is_the_value_itself_then_a_field_for_each_part_with_its_label_help_and_default() {
    let form = form("limit", json!({}));
    assert_eq!(places(&form), ["", "/n"]);
    assert_eq!(form[0].control, Control::Object);
    let n = &form[1];
    assert_eq!(n.label, "n");
    let help = "The number of rows to keep, 5 if left out; a frame of fewer rows is kept whole.";
    assert_eq!(n.help.as_deref(), Some(help));
    assert_eq!(n.stands, Stands::Default(json!(5)));
    let Control::Number(number) = n.control else {
        panic!("`n` is a number");
    };
    assert!(number.is_whole);
    assert_eq!(
        number
            .least
            .map(|least| least.at),
        Some(0.0)
    );
}

#[test]
fn a_part_stands_given_null_left_out_for_its_default_or_missing_though_required() {
    let form = form("slice", json!({ "length": null }));
    assert_eq!(at(&form, "/offset").stands, Stands::Missing);
    assert_eq!(at(&form, "/length").stands, Stands::Null);
    assert!(at(&form, "/length").may_be_null);
    assert!(!at(&form, "/offset").may_be_null);
    let form = self::form("slice", json!({ "offset": 2 }));
    assert_eq!(at(&form, "/offset").stands, Stands::Given);
    assert_eq!(at(&form, "/length").stands, Stands::Default(Value::Null));
}

#[test]
fn every_argument_of_every_built_in_block_is_drawn_from_its_schema_alone() {
    for name in BUILT_IN.names() {
        let form = form(name, json!({}));
        let properties = BUILT_IN
            .schema(name)
            .and_then(|schema| {
                polaroid_core::schema::open(BUILT_IN.defs(), schema).get("properties")
            })
            .and_then(Value::as_object)
            .map_or(0, |properties| properties.len());
        let top = form
            .iter()
            .filter(|field| {
                field
                    .at
                    .keys()
                    .count()
                    == 1
            })
            .count();
        assert_eq!(top, properties, "{name}");
        let unread: Vec<&str> = form
            .iter()
            .filter(|field| field.control == Control::Json)
            .map(|field| field.at.as_str())
            .collect();
        assert_eq!(unread, [""; 0], "{name}");
    }
}

#[test]
fn a_list_has_a_field_for_each_item_it_holds_an_expression_is_one_field_and_a_name_where_none_is() {
    let predicates = json!([{ "Column": "a" }, { "$expr": "clean" }]);
    let form = form("filter", json!({ "predicates": predicates }));
    assert_eq!(
        places(&form),
        [
            "",
            "/predicates",
            "/predicates/0",
            "/predicates/1"
        ]
    );
    assert_eq!(form[1].control, Control::List(Value::Null));
    assert_eq!(form[2].control, Control::Expression);
    // a name where an expression is taken is where its chain starts
    assert_eq!(form[3].control, Control::Expression);
    assert_eq!(form[2].label, "0");
    // a name stands where anything is taken, a number too
    let named = self::form("limit", json!({ "n": { "$value": "top" } }));
    assert_eq!(at(&named, "/n").control, Control::Name);
}

#[test]
fn a_choice_offers_each_value_with_its_help_and_a_variant_with_fields_has_them_once_picked() {
    let form = form("unique", json!({}));
    let keep = at(&form, "/options/keep_strategy");
    assert_eq!(offered(&keep.control), ["First", "Last", "None", "Any"]);
    let Control::Choice(choices) = &keep.control else {
        panic!("`keep_strategy` is a choice");
    };
    assert_eq!(
        choices[0]
            .help
            .as_deref(),
        Some("Keep the first unique row.")
    );
    assert_eq!(keep.stands, Stands::Default(json!("Any")));
    assert_eq!(picked(choices, &json!("Last")), Some(1));
    let join = self::form("join", json!({ "left_on": [], "right_on": [] }));
    let how = at(&join, "/options/how");
    let kinds = [
        "Inner", "Left", "Right", "Full", "Semi", "Anti", "Cross", "AsOf",
    ];
    assert_eq!(offered(&how.control), kinds);
    let Control::Variant(choices) = &how.control else {
        panic!("`how` is a variant");
    };
    // picking the variant with fields writes it with what each required field starts from
    let as_of = json!({ "AsOf": {
        "strategy": "Backward",
        "allow_eq": false,
        "check_sortedness": false,
    } });
    assert_eq!(choices[7].value, as_of);
    assert_eq!(picked(choices, &json!({ "AsOf": {} })), Some(7));
    let options = json!({ "how": as_of });
    let join = self::form(
        "join",
        json!({ "left_on": [], "right_on": [], "options": options }),
    );
    assert_eq!(at(&join, "/options/how/AsOf").control, Control::Object);
    assert_eq!(
        offered(&at(&join, "/options/how/AsOf/strategy").control).len(),
        3
    );
    assert_eq!(
        at(&join, "/options/how/AsOf/tolerance_str").stands,
        Stands::Default(Value::Null)
    );
}

#[test]
fn an_object_left_out_shows_its_parts_with_their_defaults_and_what_a_default_holds_is_no_ones() {
    let form = form("sort", json!({ "by": [] }));
    let listed = ["", "/by", "/options"];
    assert_eq!(places(&form)[..3], listed);
    assert_eq!(at(&form, "/options").stands, Stands::Default(Value::Null));
    let descending = at(&form, "/options/descending");
    assert_eq!(descending.control, Control::List(json!(false)));
    assert_eq!(descending.stands, Stands::Default(json!([false])));
    let first = at(&form, "/options/descending/0");
    assert_eq!(
        (first.control, first.stands),
        (Control::Flag, Stands::Default(json!(false)))
    );
    // a part that may be null and is left out is one line, whatever it would hold
    let number = json!({ "type": "number" });
    let range = json!({ "type": ["array", "null"], "prefixItems": [number, number] });
    let schema = json!({ "type": "object", "properties": { "range": range } });
    let ranged = plain(schema, json!({}));
    assert_eq!(at(&ranged, "/range").control, Control::Tuple);
    assert_eq!(
        at(&ranged, "/range/0")
            .at
            .as_str(),
        "/none"
    );
}

#[test]
fn the_forms_of_the_built_in_blocks_have_no_line_for_an_option_those_blocks_refuse() {
    let refused = [
        ("join", "/options/slice"),
        ("sort", "/options/limit"),
        ("top_k", "/options/limit"),
        ("bottom_k", "/options/limit"),
        ("scan_csv", "/options/try_parse_dates"),
    ];
    for (block, option) in refused {
        let form = form(block, json!({ "options": {} }));
        assert!(places(&form).contains(&"/options"), "{block}");
        assert!(!places(&form).contains(&option), "{block}");
    }
}

#[test]
fn a_part_of_a_default_that_is_only_written_whole_has_that_default_with_it() {
    let whole = |block: &str, args: Value, place: &str| at(&form(block, args), place).whole;
    let sort = json!({ "by": [] });
    assert_eq!(
        whole("sort", sort.clone(), "/options/descending/0"),
        Some(("/options/descending".into(), json!([false])))
    );
    assert_eq!(whole("sort", sort, "/options/descending"), None);
    let flags = json!({ "empty_as_null": true, "keep_nulls": true });
    assert_eq!(
        whole("explode", json!({ "columns": [] }), "/options/keep_nulls"),
        Some(("/options".into(), flags))
    );
    let separator = "/options/serialize_options/separator";
    assert_eq!(whole("write_csv", json!({}), separator), None);
    // a list the file has is put into as it stands
    let given = json!({ "by": [], "options": { "descending": [true] } });
    assert_eq!(whole("sort", given, "/options/descending/0"), None);
}

#[test]
fn a_map_has_a_field_for_each_entry_and_a_tuple_one_for_each_part() {
    let form = form(
        "rename",
        json!({ "mapping": { "a": "b", "per/kg": "price" } }),
    );
    assert_eq!(at(&form, "/mapping").control, Control::Map(json!("")));
    assert_eq!(at(&form, "/mapping/a").control, Control::Text(Format::Line));
    assert_eq!(at(&form, "/mapping/per~1kg").label, "per/kg");
    let options = json!({ "slice": [0, 5] });
    let join = self::form(
        "join",
        json!({ "left_on": [], "right_on": [], "options": options }),
    );
    assert_eq!(at(&join, "/options/slice").control, Control::Tuple);
    let Control::Number(len) = at(&join, "/options/slice/1").control else {
        panic!("the length of a slice is a number");
    };
    assert_eq!(
        len.least
            .map(|least| least.at),
        Some(0.0)
    );
}

#[test]
fn a_new_item_starts_from_its_default_else_null_where_it_may_be_else_the_least_it_can_hold() {
    let starts =
        |items: Value| match &plain(json!({ "type": "array", "items": items }), json!([]))[0] {
            Field {
                control: Control::List(start),
                ..
            } => start.clone(),
            _ => json!("no list"),
        };
    assert_eq!(starts(json!({ "type": "integer", "minimum": 1 })), json!(1));
    assert_eq!(
        starts(json!({ "type": "number", "exclusiveMinimum": 0 })),
        json!(0.1)
    );
    assert_eq!(
        starts(json!({ "type": "number", "default": 2.5 })),
        json!(2.5)
    );
    assert_eq!(starts(json!({ "type": ["string", "null"] })), Value::Null);
    let band = json!({
        "type": "object",
        "properties": { "lo": { "type": "number" }, "note": { "type": "string" } },
        "required": ["lo"],
    });
    assert_eq!(starts(band), json!({ "lo": 0.0 }));
    let pair =
        json!({ "type": "array", "prefixItems": [{ "type": "boolean" }, { "type": "string" }] });
    assert_eq!(starts(pair), json!([false, ""]));
    let few = json!({ "type": "array", "items": { "type": "integer" }, "minItems": 2 });
    assert_eq!(starts(few), json!([0, 0]));
}

#[test]
fn a_list_of_a_few_values_is_ticks_and_a_string_says_what_it_is_for_by_its_format() {
    let schema = json!({ "type": "object", "properties": {
        "sides": { "type": "array", "items": { "enum": ["left", "right", 3] } },
        "file": { "type": "string", "format": "path" },
        "text": { "type": "string", "format": "lines" },
        "tint": { "type": "string", "format": "color" },
        "odd": { "type": "string", "format": "uuid" },
    } });
    let form = plain(schema, json!({ "sides": ["left"] }));
    assert_eq!(
        offered(&at(&form, "/sides").control),
        ["left", "right", "3"]
    );
    assert!(matches!(at(&form, "/sides").control, Control::Ticks(_)));
    assert_eq!(
        at(&form, "/sides/0")
            .at
            .as_str(),
        "/none"
    );
    assert_eq!(at(&form, "/file").control, Control::Text(Format::Path));
    assert_eq!(at(&form, "/text").control, Control::Text(Format::Lines));
    assert_eq!(at(&form, "/tint").control, Control::Text(Format::Color));
    assert_eq!(at(&form, "/odd").control, Control::Text(Format::Line));
}

#[test]
fn a_held_value_picks_the_choice_of_the_same_value_and_a_number_by_what_it_is_worth() {
    let schema = json!({ "oneOf": [
        { "const": 5.0, "title": "five" },
        { "const": "Abc" },
        { "const": "abc" },
        { "type": "object", "properties": { "At": { "type": "integer" } }, "required": ["At"] },
        { "enum": [1, 2, 4] },
    ] });
    let form = plain(schema, json!("abc"));
    let Control::Variant(choices) = &form[0].control else {
        panic!("a tag among the cases makes a variant");
    };
    assert_eq!(
        offered(&form[0].control),
        [
            "five", "Abc", "abc", "At", "1", "2", "4"
        ]
    );
    assert_eq!(picked(choices, &json!(5)), Some(0));
    assert_eq!(picked(choices, &json!("abc")), Some(2));
    assert_eq!(picked(choices, &json!({ "At": 9 })), Some(3));
    assert_eq!(picked(choices, &json!(4.0)), Some(6));
    assert_eq!(picked(choices, &json!("ABC")), None);
}

#[test]
fn a_list_a_tuple_and_an_object_that_hold_nothing_have_the_least_they_can_hold_to_start_from() {
    let start = |schema: Value, held: Value| {
        plain(schema, held)[0]
            .start
            .clone()
    };
    let list = json!({ "type": ["array", "null"], "items": { "type": "string" } });
    let tuple = json!({
        "type": ["array", "null"],
        "prefixItems": [{ "type": "string" }, { "type": "boolean" }]
    });
    let object = json!({
        "type": ["object", "null"],
        "properties": { "name": { "type": "string" }, "rows": { "type": "integer" } },
        "required": ["name"]
    });
    assert_eq!(start(list.clone(), Value::Null), json!([]));
    assert_eq!(start(tuple, Value::Null), json!(["", false]));
    assert_eq!(start(object, Value::Null), json!({ "name": "" }));
    // what holds something is not started, and a single value is typed or picked
    assert_eq!(start(list, json!(["a"])), Value::Null);
    assert_eq!(
        start(json!({ "type": ["integer", "null"] }), Value::Null),
        Value::Null
    );
}

#[test]
fn a_definition_that_holds_itself_starts_as_null_inside_itself() {
    let twig = json!({
        "type": "object",
        "properties": { "on": { "$ref": "#/$defs/Twig" } },
        "required": ["on"],
    });
    let list = json!({ "type": "array", "items": { "$ref": "#/$defs/Twig" } });
    let form = fields(
        &json!({ "Twig": twig }),
        &list,
        &json!([]),
        &Facts::default(),
    );
    assert_eq!(form[0].control, Control::List(json!({ "on": null })));
}
