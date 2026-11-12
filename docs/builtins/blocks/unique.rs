//! The unique block: Polars' `DistinctOptionsDSL`, with a subset of columns or expressions.

use polaroid_builtins::Unique;
use polaroid_core::Refusal;
use polars::prelude::*;
use serde_json::json;

use crate::{Result, numbers, read_and_planned, refused};

#[test]
fn unique_with_no_subset_compares_every_column_and_refuses_an_empty_one() -> Result {
    let rows = df!("a" => [1i64, 1, 2], "b" => [1i64, 2, 2])?;
    let every = read_and_planned::<Unique, 1>(json!({}), [&rows])?;
    assert_eq!(every.height(), 3);
    let a = json!({ "options": { "subset": [{ "Column": "a" }] } });
    assert_eq!(read_and_planned::<Unique, 1>(a, [&rows])?.height(), 2);
    let empty = json!({ "options": { "subset": [] } });
    let why = "a subset names at least one column: leave it out to compare every column";
    let refusal = Some(Refusal::at("/options/subset", why));
    assert_eq!(refused::<Unique>(empty.clone())?, refusal);
    // planned without the refusal, Polars stops on it
    assert!(read_and_planned::<Unique, 1>(empty, [&rows]).is_err());
    Ok(())
}

#[test]
fn unique_keeps_the_first_or_the_last_of_each_duplicate_in_their_order_when_asked() -> Result {
    // eight values, so that an order by chance is one in 40320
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
