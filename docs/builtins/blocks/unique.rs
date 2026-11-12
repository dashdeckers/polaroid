//! The unique block: Polars' `DistinctOptionsDSL`, with a subset of columns or expressions.

use polaroid_builtins::Unique;
use polaroid_core::{Refusal, Stage};
use polars::prelude::*;
use serde_json::json;

use crate::{Result, checked, node, numbers, read_and_planned, refused};

#[test]
fn unique_with_no_subset_compares_every_column_and_refuses_an_empty_one() -> Result {
    // the last row repeats the first, and only it
    let rows = df!("a" => [1i64, 1, 2, 1], "b" => [1i64, 2, 2, 1])?;
    let every = read_and_planned::<Unique, 1>(json!({}), [&rows])?;
    assert_eq!(every.height(), 3);
    let a = json!({ "options": { "subset": [{ "Column": "a" }] } });
    assert_eq!(read_and_planned::<Unique, 1>(a, [&rows])?.height(), 2);
    let empty = json!({ "options": { "subset": [] } });
    let why = "a subset needs at least one entry: leave it out to compare every column";
    let refusal = Some(Refusal::at("/options/subset", why));
    assert_eq!(refused::<Unique>(empty.clone())?, refusal);
    // planned without the refusal, the streaming engine of a run panics on it
    let panic = read_and_planned::<Unique, 1>(empty, [&rows]).map_err(|error| error.to_string());
    assert_eq!(panic, Err("assertion failed: !keys.is_empty()".to_owned()));
    Ok(())
}

#[test]
fn unique_refuses_selectors_that_find_no_column_at_the_check() -> Result {
    let none = json!({ "Selector": { "Matches": "^zzz$" } });
    let pipeline = checked(json!([
        node(
            "rows",
            "rows",
            json!([]),
            json!({ "columns": { "a": [1, 1] } })
        ),
        node(
            "unique",
            "unique",
            json!(["rows/frame"]),
            json!({ "options": { "subset": [none] } })
        ),
    ]))?;
    let faults: Vec<_> = pipeline
        .faults()
        .map(|fault| (fault.stage, fault.at.clone(), fault.why.clone()))
        .collect();
    let why = r#"no column is found by cs.matches("^zzz$")"#.to_owned();
    assert_eq!(faults, [(Stage::Plan, Some("/options/subset".into()), why)]);
    Ok(())
}

#[test]
fn unique_keeps_the_first_or_the_last_of_each_duplicate_in_their_order_when_asked() -> Result {
    // eight keys, so that an order by chance is one in 40320
    let keys = [
        8i64, 3, 5, 1, 8, 7, 2, 6, 4, 3,
    ];
    let rows = df!("k" => keys, "n" => [0i64, 1, 2, 3, 4, 5, 6, 7, 8, 9])?;
    let kept = |keep: &str| -> Result<Vec<i64>> {
        let k = json!([{ "Column": "k" }]);
        let options = json!({ "subset": k, "keep_strategy": keep, "maintain_order": true });
        let unique = read_and_planned::<Unique, 1>(json!({ "options": options }), [&rows])?;
        numbers(&unique, "n")
    };
    assert_eq!(kept("First")?, [0, 1, 2, 3, 5, 6, 7, 8]);
    assert_eq!(kept("Last")?, [2, 3, 4, 5, 6, 7, 8, 9]);
    // none of the rows of a duplicate
    assert_eq!(kept("None")?, [2, 3, 5, 6, 7, 8]);
    Ok(())
}

#[test]
fn a_subset_of_unique_may_be_an_expression() -> Result {
    let rows = df!("n" => [1i64, 2, 3, 4])?;
    let odd = serde_json::to_value(col("n") % lit(2))?;
    let options = json!({ "subset": [odd], "keep_strategy": "First", "maintain_order": true });
    let unique = read_and_planned::<Unique, 1>(json!({ "options": options }), [&rows])?;
    assert_eq!(unique.get_column_names(), ["n"]);
    assert_eq!(numbers(&unique, "n")?, [1, 2]);
    Ok(())
}
