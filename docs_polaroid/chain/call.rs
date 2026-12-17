//! A call put on a place, replaced and taken away.

use polaroid_builtins::Methods;
use polaroid_chain::{called, removed, replaced, text};
use polars::prelude::*;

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
