//! `utils.split`: the rows in two, `train` and `test`, each row to one of them in its order.

use polaroid_core::FrameId;
use polars::prelude::*;
use serde_json::{Value, json};

use super::{faults, numbers, predicate, ran, used};
use crate::Result;

/// Returns the numbers 0 to 99 in a column `a`.
fn hundred() -> Value {
    json!({ "a": (0..100).collect::<Vec<i64>>() })
}

/// Returns the row numbers 0 to `len - 1` in an order that the seed `seed` makes by hashing them.
fn ordered(seed: u64) -> Expr {
    int_range(lit(0), len(), 1, IDX_DTYPE)
        .hash(seed, 0, 0, 0)
        .arg_sort(false, false)
}

/// Returns the rows a use of `utils.split` given `with` sends to `train` and to `test`, by `a`.
fn split(with: Value) -> Result<(Vec<i64>, Vec<i64>)> {
    let pipeline = used("utils.split", hundred(), with)?;
    let train = numbers(&ran(&pipeline, "train")?, "a")?;
    let test = numbers(&ran(&pipeline, "test")?, "a")?;
    Ok((train, test))
}

#[test]
fn utils_split_shares_the_rows_between_its_outputs_each_once_and_in_order() -> Result {
    let (train, test) = split(json!({}))?;
    assert_eq!(train.len(), 80);
    assert_eq!(test.len(), 20);
    assert!(train.is_sorted() && test.is_sorted());
    let mut all = [train.clone(), test].concat();
    all.sort();
    assert_eq!(all, (0..100).collect::<Vec<_>>());
    assert_ne!(train, (0..80).collect::<Vec<_>>());
    assert_eq!(
        split(json!({ "share": 0.25 }))?
            .0
            .len(),
        25
    );
    Ok(())
}

#[test]
fn utils_split_gives_train_the_share_of_the_rows_though_the_share_times_them_is_not_exact() -> Result
{
    assert_eq!(
        split(json!({ "share": 0.07 }))?
            .0
            .len(),
        7
    );
    assert_eq!(
        split(json!({ "share": 0.29 }))?
            .0
            .len(),
        29
    );
    Ok(())
}

#[test]
fn utils_split_by_the_same_seed_is_the_same_and_by_another_is_not() -> Result {
    let (first, _) = split(json!({ "seed": 3 }))?;
    assert_eq!(split(json!({ "seed": 3 }))?.0, first);
    assert_ne!(split(json!({ "seed": 4 }))?.0, first);
    assert_eq!(split(json!({}))?.0, split(json!({ "seed": 0 }))?.0);
    Ok(())
}

#[test]
fn utils_split_with_a_share_of_1_gives_every_row_to_train_and_one_outside_0_to_1_is_not_refused()
-> Result {
    let sizes = |share: f64| -> Result<(usize, usize)> {
        let (train, test) = split(json!({ "share": share }))?;
        Ok((train.len(), test.len()))
    };
    assert_eq!(sizes(1.0)?, (100, 0));
    assert_eq!(sizes(1.5)?, (100, 0));
    assert_eq!(sizes(-0.5)?, (0, 100));
    Ok(())
}

#[test]
fn utils_split_is_a_hashed_order_of_the_rows_cut_at_the_share_in_each_output() -> Result {
    let pipeline = used(
        "utils.split",
        hundred(),
        json!({ "share": 0.25, "seed": 3 }),
    )?;
    let count = len().cast(DataType::Float64);
    let is_train = (ordered(3).cast(DataType::Float64) / count).lt(lit(0.25));
    assert_eq!(predicate(&pipeline, "train_rows")?, is_train.clone());
    assert_eq!(predicate(&pipeline, "test_rows")?, is_train.not());
    Ok(())
}

#[test]
fn utils_split_collected_whole_in_one_run_puts_every_row_in_exactly_one_output() -> Result {
    for with in [
        json!({}),
        json!({ "seed": 7, "share": 0.5 }),
        json!({ "share": 0.29 }),
    ] {
        let pipeline = used("utils.split", hundred(), with.clone())?;
        let outputs = ["train", "test"].map(|output| FrameId::new("u".into(), output));
        let frames = polaroid_run::collect(&pipeline, &outputs)?;
        let mut all = Vec::new();
        for frame in &frames {
            all.extend(numbers(frame, "a")?);
        }
        all.sort();
        assert_eq!(all, (0..100).collect::<Vec<_>>(), "{with}");
    }
    Ok(())
}

#[test]
fn utils_split_given_a_seed_that_is_no_whole_number_from_0_is_a_fault_of_both_inner_nodes() -> Result
{
    let hash =
        "BinaryExpr/left/BinaryExpr/left/Cast/expr/Function/input/0/Function/function/Hash/0";
    for (seed, why) in [
        (json!(null), "invalid type: null, expected u64"),
        (json!(-1), "invalid value: integer `-1`, expected u64"),
        (
            json!(2.5),
            "invalid type: floating point `2.5`, expected u64",
        ),
    ] {
        let pipeline = used("utils.split", hundred(), json!({ "seed": seed }))?;
        let expected = [
            format!("u/train_rows, at /predicates/0/{hash}: {why}"),
            format!("u/test_rows, at /predicates/0/Function/input/0/{hash}: {why}"),
            "u/train: reads 'u/train_rows/frame', which is faulty".to_owned(),
            "u/test: reads 'u/test_rows/frame', which is faulty".to_owned(),
        ];
        assert_eq!(faults(&pipeline), expected, "{seed}");
    }
    Ok(())
}
