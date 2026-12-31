//! A call put on a place, replaced and taken away.

use polaroid_builtins::{Method, Methods};
use polaroid_chain::{called, fits, read, removed, replaced, text};
use polaroid_core::kernels::Takes;
use polars::prelude::*;
use serde_json::{Value, json};

use crate::{Result, json_of, method};

#[test]
fn a_call_is_put_on_what_stands_at_a_place_with_its_arguments_at_python_s_defaults() -> Result {
    let methods = Methods::default();
    let above = json_of(col("a").gt(lit(1)))?;
    let line = |at: &str, namespace: &str, name: &str| -> Result<String> {
        let method = method(&methods, namespace, name)?;
        Ok(text(&methods, &called(&above, &at.into(), method)))
    };
    assert_eq!(line("", "", "alias")?, r#"pl.col("a").gt(1).alias("")"#);
    assert_eq!(
        line("/BinaryExpr/right", "", "abs")?,
        r#"pl.col("a").gt(pl.lit(1).abs())"#
    );
    assert_eq!(
        line("/BinaryExpr/left", "str", "head")?,
        r#"pl.col("a").str.head().gt(1)"#
    );
    // a function takes no receiver, so it stands in place of what was there
    let column = methods
        .find("", "col", false)
        .ok_or("no col")?;
    let other = called(&above, &"/BinaryExpr/right".into(), column);
    assert_eq!(text(&methods, &other), r#"pl.col("a").gt(pl.col(""))"#);
    assert_eq!(called(&above, &"/nowhere".into(), column), above);
    Ok(())
}

#[test]
fn a_call_is_read_as_python_writes_it_with_a_text_or_a_number_for_an_argument_that_is_one() -> Result
{
    let methods = Methods::default();
    let of = |is_called| -> Vec<Method> {
        fits(&methods, is_called)
            .into_iter()
            .cloned()
            .collect()
    };
    let (called, functions) = (of(true), of(false));
    let above = json_of(col("a"))?;
    let line = |expr: &Value, offered: &[Method], typed: &str| {
        read(expr, &"".into(), offered, typed).map(|expr| text(&methods, &expr))
    };
    let start = |typed: &str| line(&Value::Null, &functions, typed);
    for (typed, line) in [
        (r#"pl.col("a")"#, r#"pl.col("a")"#),
        ("pl.col('a')", r#"pl.col("a")"#),
        // a quote of the other kind is a letter of the text
        (r#"pl.col("it's")"#, r#"pl.col("it's")"#),
    ] {
        assert_eq!(start(typed).as_deref(), Some(line));
    }
    for typed in [
        r"pl.col('it\'s')",
        r#"pl.col('say "hi"')"#,
    ] {
        assert_eq!(start(typed), None, "{typed}");
    }
    // a literal is typed bare
    assert_eq!(start("pl.lit(3)"), None);
    let after = |typed: &str| line(&above, &called, typed);
    for (typed, line) in [
        (r#" alias("b") "#, r#"pl.col("a").alias("b")"#),
        ("alias('x')", r#"pl.col("a").alias("x")"#),
        (
            "name.replace('a', 'b')",
            r#"pl.col("a").name.replace("a", value="b", …)"#,
        ),
        ("abs()", r#"pl.col("a").abs()"#),
        ("round(2)", r#"pl.col("a").round(2, …)"#),
    ] {
        assert_eq!(after(typed).as_deref(), Some(line));
    }
    // too many, of another kind, an expression, no name of a method, no bracket
    for typed in [
        "abs(1)",
        "alias(1)",
        "round(2.5)",
        "round(-1)",
        r#"gt(pl.col("b"))"#,
        // one text in Python, and quotes of both kinds
        r#"name.replace('a", "b')"#,
        r#"name.replace("a", 'b')"#,
        "nothing()",
        "alias",
    ] {
        assert_eq!(after(typed), None, "{typed}");
    }
    Ok(())
}

#[test]
fn a_call_taken_away_leaves_what_it_was_called_on_or_nothing() -> Result {
    let methods = Methods::default();
    let big = json_of(
        col("a")
            .gt(lit(1))
            .alias("big"),
    )?;
    let line = |at: &str| text(&methods, &removed(&methods, &big, &at.into()));
    assert_eq!(line(""), r#"pl.col("a").gt(1)"#);
    assert_eq!(line("/Alias/0"), r#"pl.col("a").alias("big")"#);
    assert_eq!(line("/Alias/0/BinaryExpr/left"), r#"_.gt(1).alias("big")"#);
    assert_eq!(removed(&methods, &big, &"/nowhere".into()), big);
    Ok(())
}

#[test]
fn another_call_in_its_place_is_called_on_what_the_old_one_was_and_keeps_the_arguments_both_take()
-> Result {
    let methods = Methods::default();
    let big = json_of(
        col("a")
            .gt(lit(1))
            .alias("big"),
    )?;
    let below = replaced(
        &methods,
        &big,
        &"/Alias/0".into(),
        method(&methods, "", "lt")?,
    );
    assert_eq!(text(&methods, &below), r#"pl.col("a").lt(1).alias("big")"#);
    // what the new call does not take goes with the old one
    let sum = replaced(&methods, &big, &"".into(), method(&methods, "", "sum")?);
    assert_eq!(text(&methods, &sum), r#"pl.col("a").gt(1).sum()"#);
    // an argument of the same name and another schema is at the default of the new call
    let shifted = json_of(col("a").shift(lit(2)))?;
    let every = method(&methods, "", "gather_every")?;
    assert_eq!(
        replaced(&methods, &shifted, &"".into(), every),
        every.call(json_of(col("a"))?)
    );
    Ok(())
}

#[test]
fn an_argument_that_both_calls_take_is_kept_where_the_new_call_has_no_place_for_it_yet() -> Result {
    let takes = |says: &str, most: &str, kind: Value| Takes {
        inputs: vec!["column".to_owned()],
        kwargs: json!({
            "$defs": { "Kind": { "enum": kind } },
            "properties": {
                "rate": { "type": "number", "description": says },
                "most": { "type": most },
                "kind": { "$ref": "#/$defs/Kind" },
            },
        }),
    };
    let one = takes("The rate it is read at.", "integer", json!(["low", "high"]));
    let other = takes("Samples in a second.", "string", json!(["low", "band"]));
    let methods = Methods::with([
        ("kit.one", &one),
        ("kit.other", &other),
    ]);
    let node = json!({
        "$kernel": "kit.one",
        "inputs": [{ "Column": "a" }],
        "kwargs": { "rate": 64.0, "most": 3, "kind": "low" },
    });
    let method = methods
        .find("kit", "other", false)
        .ok_or("no other")?;
    let put = replaced(&methods, &node, &"".into(), method);
    // `most` is of another type, and `kind` refers to another `Kind`
    let left = json!({
        "$kernel": "kit.other",
        "inputs": [{ "Column": "a" }],
        "kwargs": { "rate": 64.0 },
    });
    assert_eq!(put, left);
    Ok(())
}
