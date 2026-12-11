//! `utils.sample`: `n` rows of each group of `by`, picked at random, in the order of the frame.

use polars::prelude::*;
use serde_json::{Value, json};

use super::{faults, numbers, predicate, rows, shuffled, used};
use crate::Result;
use crate::shared::queries::{ENGINES, collected};

/// Returns the numbers 0 to 999 in two columns, `a` and `b`.
fn thousand() -> Value {
    let rows: Vec<i64> = (0..1000).collect();
    json!({ "a": rows, "b": rows })
}

/// Returns nine rows in the groups `a` and `b` of four rows each, and `c` of one, numbered by `i`.
fn grouped() -> Value {
    json!({
        "g": ["a", "a", "a", "a", "b", "b", "b", "b", "c"],
        "i": [0, 1, 2, 3, 0, 1, 2, 3, 0],
    })
}

#[test]
fn utils_sample_picks_other_rows_by_another_seed_and_keeps_their_order() -> Result {
    let picked = |with: Value| -> Result<Vec<i64>> {
        let sampled = rows("utils.sample", thousand(), with, "frame")?;
        assert_eq!(numbers(&sampled, "a")?, numbers(&sampled, "b")?);
        numbers(&sampled, "a")
    };
    let first = picked(json!({ "n": 5, "seed": 1 }))?;
    assert_eq!(first.len(), 5);
    assert!(first.is_sorted());
    assert_eq!(picked(json!({ "n": 5, "seed": 1 }))?, first);
    assert_ne!(picked(json!({ "n": 5, "seed": 2 }))?, first);
    assert_eq!(
        picked(json!({ "n": 5 }))?,
        picked(json!({ "n": 5, "seed": 0 }))?
    );
    assert_ne!(first, [0, 1, 2, 3, 4]);
    assert_eq!(picked(json!({ "n": 2000, "seed": 1 }))?.len(), 1000);
    assert!(picked(json!({ "n": 0, "seed": 1 }))?.is_empty());
    Ok(())
}

#[test]
fn utils_sample_keeps_n_rows_of_each_group_alike_in_groups_of_one_length() -> Result {
    let by = json!([{ "Column": "g" }]);
    let kept = |with: Value| rows("utils.sample", grouped(), with, "frame");
    let sampled = kept(json!({ "by": by, "n": 2, "seed": 7 }))?;
    let of = |group: &str| -> Result<Vec<i64>> {
        let rows = sampled
            .clone()
            .lazy()
            .filter(col("g").eq(lit(group)))
            .collect()?;
        numbers(&rows, "i")
    };
    assert_eq!(of("a")?.len(), 2);
    assert_eq!(of("a")?, of("b")?);
    assert_eq!(of("c")?, [0]);
    assert_eq!(kept(json!({ "n": 3 }))?.height(), 3);
    assert!(kept(json!({ "by": by, "n": 2, "seed": 7 }))?.equals(&sampled));
    assert_eq!(kept(json!({ "by": by }))?.height(), 3);
    Ok(())
}

#[test]
fn utils_sample_without_by_picks_the_rows_of_one_shuffle_of_the_frame_in_both_engines() -> Result {
    let frame = df!("a" => (0..1000i64).collect::<Vec<_>>())?;
    for (n, seed) in [
        (1 as IdxSize, 0),
        (5, 1),
        (5, 2),
        (300, 9),
        (2000, 3),
    ] {
        let sampled = rows(
            "utils.sample",
            json!({ "a": (0..1000).collect::<Vec<i64>>() }),
            json!({ "n": n, "seed": seed }),
            "frame",
        )?;
        let plain = frame
            .clone()
            .lazy()
            .filter(shuffled(seed).lt(lit(n)));
        for engine in ENGINES {
            assert!(
                collected(plain.clone(), engine)?.equals(&sampled),
                "{n} {seed} {engine:?}"
            );
        }
    }
    Ok(())
}

#[test]
fn utils_sample_with_by_is_a_shuffle_over_by_cut_at_n() -> Result {
    let with = json!({ "by": [{ "Column": "g" }], "n": 2, "seed": 7 });
    let pipeline = used("utils.sample", grouped(), with)?;
    let plain = shuffled(7)
        .over([col("g")])?
        .lt(lit(2 as IdxSize));
    assert_eq!(predicate(&pipeline, "kept")?, plain);
    Ok(())
}

#[test]
fn utils_sample_switched_off_hands_every_row_on() -> Result {
    let sampled = rows(
        "utils.sample",
        grouped(),
        json!({ "enabled": false }),
        "frame",
    )?;
    assert_eq!(numbers(&sampled, "i")?, [0, 1, 2, 3, 0, 1, 2, 3, 0]);
    Ok(())
}

#[test]
fn utils_sample_takes_n_as_any_whole_number_and_by_as_expressions() -> Result {
    let none = rows("utils.sample", grouped(), json!({ "n": -1 }), "frame")?;
    assert_eq!(none.height(), 0);
    let first = |with: Value| -> Result<Option<String>> {
        let pipeline = used("utils.sample", grouped(), with)?;
        Ok(faults(&pipeline)
            .first()
            .cloned())
    };
    let fraction = "u/kept, at /predicates/0/BinaryExpr/right/Literal/Dyn/Int: invalid type: \
                    floating point `2.5`, expected i128";
    assert_eq!(first(json!({ "n": 2.5 }))?.as_deref(), Some(fraction));
    let text = first(json!({ "by": ["g"] }))?.unwrap_or_default();
    assert!(
        text.starts_with(
            "u/kept, at /predicates/0/BinaryExpr/left/Over/partition_by: unknown variant `g`"
        ),
        "{text}"
    );
    Ok(())
}
