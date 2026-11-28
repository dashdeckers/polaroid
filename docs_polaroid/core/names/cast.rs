//! An expression where a number, a text or a flag is taken: worked out over no rows and no columns.

use polaroid_core::Document;
use polars::prelude::{DataType, len};
use serde_json::{Value, json};

use super::{binary, call, col, document, expr, hole, lit, node, resolved, shop, written};

/// Returns the shop with expressions that come to a number, a text, a flag, or something else.
fn worked() -> Document {
    let mut shop = document(shop());
    let date = polars::prelude::lit(0).cast(DataType::Date);
    let price = polars::prelude::lit(1.5).cast(DataType::Decimal(10, 2));
    let band = json!({ "Literal": { "$value": "bands", "at": "/cheap" } });
    let band_hi = json!({ "Function": {
        "input": [expr("band")],
        "function": { "StructExpr": { "FieldByName": "hi" } },
    } });
    shop.values
        .insert("pairs".into(), json!([1, 2]));
    for (name, expression) in [
        ("top_n", lit(2)),
        ("twice_n", binary(expr("top_n"), "Multiply", lit(2))),
        ("half_n", binary(expr("twice_n"), "Multiply", lit(0.5))),
        ("is_big", binary(lit(3), "Gt", lit(2))),
        ("gross", binary(col("price"), "Multiply", expr("rate"))),
        ("count", written(len())),
        ("vast", lit(1e30)),
        ("bound", lit(2f64.powi(63))),
        ("huge", lit(u64::MAX)),
        ("date", written(date.clone())),
        ("date_text", written(date.cast(DataType::String))),
        ("price", written(price.clone())),
        ("price_float", written(price.cast(DataType::Float64))),
        ("band", band),
        ("band_hi", band_hi),
        ("pair", json!({ "Literal": { "$value": "pairs" } })),
    ] {
        shop.expressions
            .insert(name.into(), expression);
    }
    shop
}

/// Resolves `args` for `block` in the shop, or returns why they are refused.
fn read(
    block: &str,
    args: Value,
) -> Result<Value, String> {
    resolved(&worked(), &node(block, args, json!({}))).map_err(|fault| fault.why)
}

#[test]
fn a_number_arg_may_name_an_expression_that_is_a_number() {
    assert_eq!(
        read("limit", json!({ "n": expr("top_n") })),
        Ok(json!({ "n": 2 }))
    );
    assert_eq!(
        read("limit", json!({ "n": expr("twice_n") })),
        Ok(json!({ "n": 4 }))
    );
    // a float that is whole is a whole number where one is taken
    assert_eq!(
        read("limit", json!({ "n": expr("half_n") })),
        Ok(json!({ "n": 2 }))
    );
    let twice = call("twice", json!({ "n": lit(2) }));
    assert_eq!(read("limit", json!({ "n": twice })), Ok(json!({ "n": 4 })));
}

#[test]
fn a_text_and_a_flag_arg_may_name_expressions_that_are_one() {
    let args = json!({ "title": expr("word"), "shown": expr("is_big"), "ratio": expr("rate") });
    let read_as = json!({ "title": "big", "shown": true, "ratio": 0.19 });
    assert_eq!(read("label", args), Ok(read_as));
    let title = read("label", json!({ "title": expr("rate") }));
    assert_eq!(
        title,
        Err("`rate` is no text, which `title` takes".to_owned())
    );
    let shown = read("label", json!({ "shown": expr("word") }));
    let why = "`word` is not true or false, which `shown` takes";
    assert_eq!(shown, Err(why.to_owned()));
}

#[test]
fn a_number_arg_refuses_an_expression_that_is_not_a_fitting_number() {
    let n = |name: &str| read("limit", json!({ "n": expr(name) }));
    let refused = |why: &str| Err(why.to_owned());
    assert_eq!(n("gross"), refused("`gross` is no number, which `n` takes"));
    assert_eq!(
        n("rate"),
        refused("`rate` is no whole number, which `n` takes")
    );
    assert_eq!(n("none"), refused("no expression is called 'none'"));
    // nor is a row count or two rows, and a float of 2^63 or more is not whole
    assert_eq!(n("count"), refused("`count` is no number, which `n` takes"));
    assert_eq!(n("pair"), refused("`pair` is no number, which `n` takes"));
    assert_eq!(
        n("vast"),
        refused("`vast` is no whole number, which `n` takes")
    );
    assert_eq!(
        n("bound"),
        refused("`bound` is no whole number, which `n` takes")
    );
    assert_eq!(
        n("huge"),
        refused("`huge` is no whole number, which `n` takes")
    );
}

#[test]
fn a_whole_number_above_the_largest_i64_is_still_a_number() {
    let share = read("label", json!({ "share": expr("huge") }));
    assert_eq!(share, Ok(json!({ "share": u64::MAX })));
}

#[test]
fn a_list_or_a_struct_is_no_text() {
    let band = read("label", json!({ "title": expr("band") }));
    assert_eq!(
        band,
        Err("`band` is no text, which `title` takes".to_owned())
    );
}

#[test]
fn a_result_of_any_other_kind_is_refused_until_the_expression_casts_it() {
    let date = read("label", json!({ "title": expr("date") }));
    let why = "`date` is a date, and `title` takes text: cast it to text";
    assert_eq!(date, Err(why.to_owned()));
    let text = read("label", json!({ "title": expr("date_text") }));
    assert_eq!(text, Ok(json!({ "title": "1970-01-01" })));
    let price = read("label", json!({ "share": expr("price") }));
    let why = "`price` is a decimal[10,2], and `share` takes a number: cast it to a float";
    assert_eq!(price, Err(why.to_owned()));
    let float = read("label", json!({ "share": expr("price_float") }));
    assert_eq!(float, Ok(json!({ "share": 1.5 })));
}

#[test]
fn an_expression_in_a_list_of_expressions_stays_an_expression() {
    let args = json!({ "k": expr("top_n"), "by": [expr("twice_n")] });
    let twice = binary(lit(2), "Multiply", lit(2));
    assert_eq!(read("top_k", args), Ok(json!({ "k": 2, "by": [twice] })));
}

#[test]
fn an_expression_where_the_schema_says_nothing_is_not_worked_out() {
    let args = json!({ "n": 1, "note": expr("top_n") });
    assert_eq!(read("limit", args), Ok(json!({ "n": 1, "note": lit(2) })));
}

#[test]
fn an_entry_of_a_map_takes_an_expression_as_its_entries_take_it() {
    let paint = |colour: Value| read("paint", json!({ "colours": { "fast": colour } }));
    assert_eq!(
        paint(expr("word")),
        Ok(json!({ "colours": { "fast": "big" } }))
    );
    let why = "`rate` is no text, which `colours/fast` takes";
    assert_eq!(paint(expr("rate")), Err(why.to_owned()));
}

#[test]
fn a_field_of_a_struct_literal_is_worked_out_where_a_number_is_taken() {
    assert_eq!(
        read("limit", json!({ "n": expr("band_hi") })),
        Ok(json!({ "n": 10 }))
    );
}

#[test]
fn an_object_given_to_a_hole_is_worked_out_and_anything_else_is_left_for_the_block() {
    let share = |given: Value| {
        let out = node(
            "label",
            json!({ "share": hole("h", "") }),
            json!({ "h": given }),
        );
        resolved(&worked(), &out).map_err(|fault| fault.why)
    };
    assert_eq!(share(json!("half")), Ok(json!({ "share": "half" })));
    assert_eq!(share(expr("half_n")), Ok(json!({ "share": 2.0 })));
    let why = "`$h` is no number, which `share` takes";
    assert_eq!(share(expr("word")), Err(why.to_owned()));
    assert_eq!(share(json!({ "lo": 1 })), Err(why.to_owned()));
}
