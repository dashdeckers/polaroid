//! An expression on one line, as Python writes it.

use polaroid_builtins::Methods;
use polaroid_chain::{arguments, is_bare, literal_of, on_line, tag, text, typed};
use polaroid_core::Kernels;
use polaroid_core::kernels::kernel;
use polars::prelude::*;
use serde_json::{Value, json};

use crate::{Result, json_of, method};

/// Returns `expr` on one line.
fn line(expr: Expr) -> Result<String> {
    Ok(text(&Methods::default(), &json_of(expr)?))
}

/// Returns the expression `json` on one line.
fn read(json: Value) -> String {
    text(&Methods::default(), &json)
}

#[test]
fn a_chain_is_written_from_what_it_starts_from_with_each_call_after_a_dot_in_its_namespace()
-> Result {
    let big = col("a")
        .gt(lit(1))
        .alias("big");
    assert_eq!(line(big)?, r#"pl.col("a").gt(1).alias("big")"#);
    let first = col("names")
        .list()
        .sort(SortOptions::default())
        .list()
        .first();
    assert_eq!(
        line(first)?,
        r#"pl.col("names").list.sort(False, …).list.get(0, null_on_oob=True)"#
    );
    assert_eq!(line(len())?, "pl.len()");
    let both = concat_list([col("a"), col("b")])?;
    assert_eq!(line(both)?, r#"pl.concat_list(pl.col("a"), pl.col("b"))"#);
    // an operator is the method Python has for it
    assert_eq!(line(col("a") + lit(2))?, r#"pl.col("a").add(2)"#);
    Ok(())
}

#[test]
fn a_literal_is_its_bare_value_as_python_writes_it() -> Result {
    let flagged = lit(true).and(col("b"));
    assert_eq!(line(flagged)?, r#"pl.lit(True).and_(pl.col("b"))"#);
    let said = when(col("a").gt(lit(1.5)))
        .then(lit("hi"))
        .otherwise(lit(false));
    assert_eq!(line(said)?, r#"pl.when(pl.col("a").gt(1.5), "hi", False)"#);
    let filled = col("a").fill_null(lit(NULL));
    assert_eq!(line(filled)?, r#"pl.col("a").fill_null(None)"#);
    Ok(())
}

#[test]
fn an_input_at_its_default_is_left_off_the_end_and_an_option_left_out_is_three_dots() -> Result {
    let from = |length: Expr| col("a").slice(lit(1), length);
    assert_eq!(line(from(lit(NULL)))?, r#"pl.col("a").slice(1)"#);
    assert_eq!(line(from(lit(3)))?, r#"pl.col("a").slice(1, 3)"#);
    let found = col("s")
        .str()
        .contains(lit("x"), true);
    assert_eq!(line(found)?, r#"pl.col("s").str.contains("x", …)"#);
    // a call of no inputs shows its first option where that is plain
    let cast = col("a").strict_cast(DataType::String);
    assert_eq!(line(cast)?, r#"pl.col("a").cast(pl.String, …)"#);
    let sorted = col("a").sort_by([col("b")], SortMultipleOptions::default());
    assert_eq!(line(sorted)?, r#"pl.col("a").sort_by(pl.col("b"), …)"#);
    Ok(())
}

#[test]
fn an_option_that_is_not_at_its_default_stands_under_its_name_and_as_three_dots_where_it_is_no_line()
-> Result {
    let rounded = col("a").round(3, RoundMode::HalfAwayFromZero);
    assert_eq!(
        line(rounded)?,
        r#"pl.col("a").round(3, mode="HalfAwayFromZero")"#
    );
    let down = SortMultipleOptions::default().with_order_descending(true);
    let sorted = col("a").sort_by([col("b")], down);
    assert_eq!(
        line(sorted)?,
        r#"pl.col("a").sort_by(pl.col("b"), sort_options=…)"#
    );
    Ok(())
}

#[test]
fn the_arguments_on_a_line_are_the_inputs_that_are_set_or_kept_and_it_says_if_any_is_left_out()
-> Result {
    let methods = Methods::default();
    let slice = method(&methods, "", "slice")?;
    let node = json_of(col("a").slice(lit(1), lit(NULL)))?;
    let names = |is_kept: bool| {
        let (shown, leaves) = on_line(
            slice,
            &node,
            |arg| is_kept && arg.name == "length",
            |_| true,
        );
        let names: Vec<&str> = shown
            .iter()
            .map(|(arg, _)| arg.name.as_str())
            .collect();
        (names, leaves)
    };
    assert_eq!(names(false), (vec!["offset"], true));
    // an argument a person edits on the line stays on it, at its default or not
    assert_eq!(names(true), (vec!["offset", "length"], false));
    // the first option of a call of no inputs needs no name where the line draws it
    let cast = method(&methods, "", "cast")?;
    let node = json_of(col("a").strict_cast(DataType::Int64))?;
    for is_drawn in [true, false] {
        let (shown, _) = on_line(cast, &node, |_| false, |_| is_drawn);
        let named: Vec<bool> = shown
            .iter()
            .map(|(_, is_named)| *is_named)
            .collect();
        assert_eq!(named, [!is_drawn]);
    }
    Ok(())
}

#[test]
fn a_name_is_written_with_its_sign_and_a_call_of_one_with_what_it_gives_each_hole() -> Result {
    assert_eq!(read(json!({ "$expr": "clean" })), "@clean");
    assert_eq!(read(json!({ "$arg": "x" })), "$x");
    let with = json!({
        "by": { "Column": "a" },
        "n": 3,
        "t": { "Literal": { "Dyn": { "Int": 5 } } },
        "v": { "$value": "top" },
    });
    let call = json!({ "$expr": "rate", "with": with });
    assert_eq!(read(call), r#"@rate(by=pl.col("a"), n=3, t=5, v=@top)"#);
    // a value under a literal is the value's name, with the part it reads
    assert_eq!(
        read(json!({ "Literal": { "$value": "top", "at": "/lo" } })),
        "@top.lo"
    );
    let methods = Methods::default();
    let sum = method(&methods, "", "sum")?.call(json!({ "$arg": "x" }));
    assert_eq!(text(&methods, &sum), "$x.sum()");
    Ok(())
}

#[test]
fn nothing_is_an_underscore_and_a_node_of_no_method_is_its_variant_in_brackets() -> Result {
    assert_eq!(read(Value::Null), "_");
    assert_eq!(read(json!({ "Nope": 1 })), "<Nope>");
    let methods = Methods::default();
    let above = method(&methods, "", "gt")?.call(json!({ "Column": "a" }));
    assert_eq!(text(&methods, &above), r#"pl.col("a").gt(_)"#);
    Ok(())
}

#[test]
fn an_input_that_has_to_be_given_and_is_not_is_an_underscore() {
    let kernels = Kernels::new([kernel(
        "t.pair",
        &["left", "right"],
        &json!({}),
        |_, _| Ok(lit(0)),
    )]);
    let methods = Methods::new(&kernels);
    for inputs in [
        json!([{ "Column": "a" }, null]),
        json!([{ "Column": "a" }]),
    ] {
        let call = json!({ "$kernel": "t.pair", "inputs": inputs, "kwargs": {} });
        assert_eq!(text(&methods, &call), r#"t.pair(pl.col("a"), _)"#);
    }
}

#[test]
fn a_kernel_is_written_as_a_function_of_its_plugin() {
    let kwargs = json!({ "type": "object", "properties": { "n": { "type": "integer" } } });
    let kernels = Kernels::new([kernel(
        "t.mean",
        &["column"],
        &kwargs,
        |_, _| Ok(lit(0)),
    )]);
    let call = json!({ "$kernel": "t.mean", "inputs": [{ "Column": "a" }], "kwargs": { "n": 2 } });
    assert_eq!(
        text(&Methods::new(&kernels), &call),
        r#"t.mean(pl.col("a"), n=2)"#
    );
}

#[test]
fn an_option_that_has_to_be_given_and_is_not_stands_under_its_name() {
    let kwargs = json!({
        "type": "object",
        "properties": { "n": { "type": "integer" }, "skip": { "type": "integer" } },
        "required": ["n"],
    });
    let kernels = Kernels::new([kernel(
        "t.mean",
        &["column"],
        &kwargs,
        |_, _| Ok(lit(0)),
    )]);
    let call = json!({ "$kernel": "t.mean", "inputs": [{ "Column": "a" }], "kwargs": {} });
    assert_eq!(
        text(&Methods::new(&kernels), &call),
        r#"t.mean(pl.col("a"), n=None, …)"#
    );
}

#[test]
fn a_literal_is_typed_as_its_bare_value_and_what_is_typed_is_the_literal_polars_writes() -> Result {
    let typed_as = |expr: Expr| Ok::<_, Box<dyn std::error::Error>>(typed(&json_of(expr)?));
    for (written, expr) in [
        ("3", lit(3)),
        ("1.5", lit(1.5)),
        ("True", lit(true)),
        ("hi", lit("hi")),
    ] {
        assert_eq!(typed_as(expr.clone())?.as_deref(), Some(written));
        assert_eq!(
            json!({ "Literal": literal_of(written) }),
            json_of(expr)?,
            "{written}"
        );
    }
    // a text that would read as something else is typed in quotes, which are no part of it
    assert_eq!(typed_as(lit("3"))?.as_deref(), Some(r#""3""#));
    assert_eq!(literal_of(r#""3""#), json!({ "Scalar": { "String": "3" } }));
    assert!(is_bare("hi") && !is_bare("3") && !is_bare("True") && !is_bare(r#""hi""#));
    assert_eq!(typed(&json_of(col("a"))?), None);
    // nothing is `None`, so a text of no letters is typed in quotes
    assert_eq!(typed_as(lit(NULL))?.as_deref(), Some(""));
    assert_eq!(typed_as(lit(""))?.as_deref(), Some(r#""""#));
    for nothing in ["", "None"] {
        assert_eq!(
            json!({ "Literal": literal_of(nothing) }),
            json_of(lit(NULL))?
        );
    }
    Ok(())
}

#[test]
fn a_number_is_read_as_python_writes_it() {
    let float = |number: f64| json!({ "Dyn": { "Float": number } });
    for (typed, literal) in [
        (".5", float(0.5)),
        ("-.5", float(-0.5)),
        ("2.", float(2.0)),
        ("1_0.5", float(10.5)),
        ("1_000", json!({ "Dyn": { "Int": 1000 } })),
    ] {
        assert_eq!(literal_of(typed), literal, "{typed}");
    }
    for text in [
        ".", "-", "1_", "_1", "1__0", "007", "+5", "+.5", "inf", "1.2.3",
    ] {
        assert!(is_bare(text), "{text}");
    }
}

#[test]
fn quotes_of_either_kind_stand_about_a_text_as_python_has_them() -> Result {
    for quoted in [r#""a b""#, "'a b'"] {
        assert_eq!(literal_of(quoted), json!({ "Scalar": { "String": "a b" } }));
        assert!(!is_bare(quoted));
    }
    // a text that begins and ends in a quote is typed in quotes of its own
    assert_eq!(typed(&json_of(lit("'a'"))?).as_deref(), Some(r#""'a'""#));
    Ok(())
}

#[test]
fn the_tag_of_a_variant_is_written_as_python_has_it() -> Result {
    assert_eq!(tag("Literal"), ("pl", ".", ""));
    assert_eq!(tag("Quantile"), ("Quantile", "(", ")"));
    // the text of a data type that is named outright is made of it
    let cast = line(col("a").cast(DataType::Int64))?;
    assert!(cast.contains("pl.Int64"), "{cast}");
    Ok(())
}

#[test]
fn the_arguments_of_a_call_are_written_alone_for_its_line() -> Result {
    let methods = Methods::default();
    let big = json_of(col("a").gt(lit(1)))?;
    let gt = method(&methods, "", "gt")?;
    assert_eq!(arguments(&methods, gt, &big), "1");
    Ok(())
}
