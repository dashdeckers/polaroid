//! `utils.split`: the rows in two, `train` and `test`, each row to one of them in its order.

use polaroid_core::FrameId;
use polars::prelude::*;
use serde_json::{Value, json};

use super::{faults, numbers, predicate, ran, shuffled, used};
use crate::Result;

/// Returns the numbers 0 to 99 in a column `a`.
fn hundred() -> Value {
    json!({ "a": (0..100).collect::<Vec<i64>>() })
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
fn utils_split_is_the_old_blocks_expression_in_each_output() -> Result {
    let pipeline = used(
        "utils.split",
        hundred(),
        json!({ "share": 0.25, "seed": 3 }),
    )?;
    let count = len().cast(DataType::Float64);
    let is_train = (shuffled(3).cast(DataType::Float64) / count).lt(lit(0.25));
    assert_eq!(predicate(&pipeline, "train_rows")?, is_train.clone());
    assert_eq!(predicate(&pipeline, "test_rows")?, is_train.not());
    Ok(())
}

#[test]
fn utils_split_given_no_seed_picks_anew_at_every_collect() -> Result {
    let pipeline = used("utils.split", hundred(), json!({ "seed": null }))?;
    assert_eq!(faults(&pipeline), Vec::<String>::new());
    let frame = FrameId::new("u".into(), "train");
    let train = || -> Result<Vec<i64>> {
        let rows = polaroid_run::collect(&pipeline, std::slice::from_ref(&frame))?;
        numbers(
            rows.first()
                .ok_or("the run gives a frame")?,
            "a",
        )
    };
    assert_ne!(train()?, train()?);
    Ok(())
}
