//! The blocks of rows: limit and tail, of five rows when `n` is left out, and slice.

use polaroid_builtins::{Limit, Slice, Tail};
use polars::prelude::*;
use serde_json::{Value, json};

use crate::{Result, numbers, read_and_planned};

#[test]
fn limit_and_tail_keep_the_first_and_the_last_rows_and_five_when_n_is_left_out() -> Result {
    let rows = df!("a" => [0i64, 1, 2, 3, 4, 5, 6, 7])?;
    let limit = |args: Value| numbers(&read_and_planned::<Limit, 1>(args, [&rows])?, "a");
    let tail = |args: Value| numbers(&read_and_planned::<Tail, 1>(args, [&rows])?, "a");
    assert_eq!(limit(json!({ "n": 2 }))?, [0, 1]);
    assert_eq!(tail(json!({ "n": 3 }))?, [5, 6, 7]);
    // a frame of fewer rows is kept whole
    assert_eq!(limit(json!({ "n": 9 }))?, numbers(&rows, "a")?);
    assert_eq!(tail(json!({ "n": 9 }))?, numbers(&rows, "a")?);
    assert_eq!(limit(json!({}))?, [0, 1, 2, 3, 4]);
    assert_eq!(tail(json!({}))?, [3, 4, 5, 6, 7]);
    Ok(())
}

#[test]
fn slice_keeps_rows_from_an_offset_and_a_negative_offset_counts_from_the_end() -> Result {
    let rows = df!("a" => [1i64, 2, 3, 4])?;
    let slice = |args: Value| numbers(&read_and_planned::<Slice, 1>(args, [&rows])?, "a");
    assert_eq!(slice(json!({ "offset": 1, "length": 2 }))?, [2, 3]);
    // an offset near the end keeps only the rows left
    assert_eq!(slice(json!({ "offset": -1, "length": 2 }))?, [4]);
    Ok(())
}

#[test]
fn slice_with_no_length_keeps_every_row_from_the_offset_on() -> Result {
    let rows = df!("a" => [1i64, 2, 3, 4])?;
    let slice = |args: Value| numbers(&read_and_planned::<Slice, 1>(args, [&rows])?, "a");
    assert_eq!(slice(json!({ "offset": 1 }))?, [2, 3, 4]);
    assert_eq!(slice(json!({ "offset": -3 }))?, [2, 3, 4]);
    Ok(())
}
