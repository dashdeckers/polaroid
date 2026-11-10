//! `strict` in `agg_lists`: a row with values past `list_length` is refused, or cut without it.

use polars::prelude::*;
use serde_json::json;

use super::{ENGINES, agg_lists, aggregated, frame, kwargs};
use crate::{Result, collected, lists, nullable};

#[test]
fn under_strict_a_row_with_a_value_past_list_length_is_refused_with_its_length_and_no_row() {
    let refused = |group: &Series| {
        aggregated(kwargs(2, "mean"), group)
            .err()
            .map(|error| error.to_string())
    };
    let why = "agg_lists: a row has list length 3 with non-null values past list_length=2 \
        (strict=true)";
    let long = lists("v", &[&[1.0, 2.0], &[1.0, 2.0, 3.0]]);
    assert_eq!(refused(&long).as_deref(), Some(why));
    let nan = lists("v", &[&[1.0, 2.0, f64::NAN]]);
    assert_eq!(refused(&nan).as_deref(), Some(why));
}

#[test]
fn a_tail_of_nulls_passes_strict_and_without_strict_a_long_row_is_cut() -> Result {
    let tail = [
        Some(1.0),
        Some(2.0),
        None,
        None,
    ];
    let padded = nullable("v", &[Some(&tail), Some(&tail)]);
    let mean = aggregated(kwargs(2, "mean"), &padded)?;
    assert_eq!(mean, [Some(1.0), Some(2.0)]);
    let long = lists(
        "v",
        &[
            &[1.0, 2.0, 30.0],
            &[3.0, 4.0, 50.0],
        ],
    );
    let mut lenient = kwargs(2, "mean");
    lenient["strict"] = json!(false);
    assert_eq!(aggregated(lenient, &long)?, [Some(2.0), Some(3.0)]);
    let short = nullable(
        "v",
        &[
            Some(&[Some(1.0), Some(2.0)]),
            Some(&[Some(3.0)]),
            None,
        ],
    );
    let mean = aggregated(kwargs(2, "mean"), &short)?;
    assert_eq!(mean, [Some(2.0), Some(2.0)]);
    Ok(())
}

#[test]
fn under_strict_a_query_with_a_long_row_fails_with_the_kernels_text_in_both_engines() -> Result {
    let list = DataType::List(Box::new(DataType::Float64));
    let rows = frame(&[1, 1], &[&[1.0, 2.0], &[1.0, 2.0, 3.0]], &list)?;
    let mean = agg_lists(kwargs(2, "mean"), col("v"))?;
    let plan = rows
        .group_by([col("g")])
        .agg([mean]);
    for engine in ENGINES {
        let why = collected(plan.clone(), engine)
            .err()
            .map(|error| error.to_string())
            .unwrap_or_default();
        let text = "agg_lists: a row has list length 3 with non-null values past list_length=2";
        assert!(why.contains(text), "{why}");
    }
    Ok(())
}
