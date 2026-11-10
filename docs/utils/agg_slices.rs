//! The kernel `agg_slices`: which values a row selects, and what a selection of none is.

mod dtypes;
mod queries;

use polaroid_utils::{AggSlices, Aggregation, Bound, Empty, Kernel, Range};
use polars::prelude::*;
use serde_json::{Value, json};

use crate::{Result, floats, lists, nullable, same};

/// Returns the kernel of `kwargs`, written as Python sends them.
fn kernel(kwargs: Value) -> Result<AggSlices> {
    Ok(serde_json::from_value(kwargs)?)
}

/// Returns what the kernel of `kwargs` makes of each row of `values` and `indices`, as floats.
fn aggregated(
    kwargs: Value,
    values: &Series,
    indices: &Series,
) -> Result<Vec<Option<f64>>> {
    let column = kernel(kwargs)?.call(&[
        values.clone(),
        indices.clone(),
    ])?;
    floats(&column)
}

/// Returns `aggregation` over the values 0 to 10 at the indices 0 to 10, one row, as one float.
fn over_ramp(
    aggregation: &str,
    include: Value,
    exclude: Value,
) -> Result<Option<f64>> {
    let ramp = (0..=10)
        .map(f64::from)
        .collect::<Vec<_>>();
    let ramp = lists("ramp", &[&ramp]);
    let kwargs = json!({
        "aggregation": aggregation,
        "slices_include": include,
        "slices_exclude": exclude,
        "empty": "null",
    });
    Ok(aggregated(kwargs, &ramp, &ramp)?
        .first()
        .copied()
        .flatten())
}

#[test]
fn agg_slices_aggregates_the_values_whose_index_is_in_an_included_range() -> Result {
    assert_eq!(
        over_ramp("mean", json!([[2.0, 4.0]]), json!(null))?,
        Some(3.0)
    );
    assert_eq!(over_ramp("sum", json!([[2, 4]]), json!(null))?, Some(9.0));
    let half_open = json!([[[2.0, "closed"], [4.0, "open"]]]);
    assert_eq!(over_ramp("count", half_open, json!(null))?, Some(2.0));
    Ok(())
}

#[test]
fn an_index_in_two_included_ranges_counts_once_and_one_in_an_excluded_range_never() -> Result {
    let overlapping = json!([
        [[0.0, "closed"], [2.0, "open"]],
        [[0.0, "closed"], [5.0, "open"]]
    ]);
    assert_eq!(over_ramp("count", overlapping, json!(null))?, Some(5.0));
    assert_eq!(
        over_ramp("count", json!([[0.0, 2.0], [0.0, 2.0]]), json!(null))?,
        Some(3.0)
    );
    let range = json!([[[0.0, "closed"], [5.0, "open"]]]);
    assert_eq!(over_ramp("count", range.clone(), range)?, Some(0.0));
    let points = (0..300)
        .map(|i| json!([[i, "closed"], [i, "closed"]]))
        .collect::<Value>();
    assert_eq!(over_ramp("count", points, json!(null))?, Some(11.0));
    Ok(())
}

#[test]
fn with_no_included_ranges_every_index_but_nan_is_in_and_excluded_ranges_carve_it_up() -> Result {
    assert_eq!(
        over_ramp("count", json!(null), json!([[2.0, 4.0]]))?,
        Some(8.0)
    );
    let point = json!([[
        [1.0, "closed"],
        [1.0, "closed"]
    ]]);
    assert_eq!(over_ramp("count", json!(null), point)?, Some(10.0));
    let kwargs = json!({ "aggregation": "count", "empty": "null" });
    let values = lists("v", &[&[1.0, 2.0, 3.0]]);
    let indices = lists("i", &[&[0.0, f64::NAN, 2.0]]);
    assert_eq!(aggregated(kwargs, &values, &indices)?, [Some(2.0)]);
    Ok(())
}

#[test]
fn a_selection_of_none_is_null_but_count_is_zero_and_sum_follows_empty() -> Result {
    let nowhere = json!([[100.0, 200.0]]);
    assert_eq!(over_ramp("mean", nowhere.clone(), json!(null))?, None);
    assert_eq!(over_ramp("count", nowhere.clone(), json!(null))?, Some(0.0));
    assert_eq!(over_ramp("sum", nowhere.clone(), json!(null))?, None);
    let kwargs = json!({ "aggregation": "sum", "slices_include": nowhere, "empty": "zero" });
    let ramp = lists("v", &[&[0.0, 1.0, 2.0]]);
    let zero = aggregated(kwargs, &ramp, &ramp)?;
    assert!(same(zero[0], Some(0.0)), "the sum of none is +0.0");
    Ok(())
}

#[test]
fn a_range_with_a_nan_bound_or_its_bounds_inverted_is_a_selection_of_none() -> Result {
    let inverted = json!([[2.0, 0.0]]);
    assert_eq!(over_ramp("mean", inverted.clone(), json!(null))?, None);
    assert_eq!(over_ramp("count", inverted, json!(null))?, Some(0.0));
    let nan = Range {
        lower: (f64::NAN, Bound::Closed),
        upper: (1.0, Bound::Closed),
    };
    let kernel = AggSlices {
        aggregation: Aggregation::Count,
        slices_include: Some(vec![nan]),
        slices_exclude: None,
        empty: Empty::Null,
    };
    let values = lists("v", &[&[1.0, 2.0]]);
    let indices = lists("i", &[&[0.0, 1.0]]);
    assert_eq!(floats(&kernel.call(&[values, indices])?)?, [Some(0.0)]);
    Ok(())
}

#[test]
fn an_empty_list_is_a_selection_of_none() -> Result {
    let empty = lists("v", &[&[]]);
    let read = |aggregation: &str, empty_is: &str| {
        let kwargs = json!({ "aggregation": aggregation, "empty": empty_is });
        aggregated(kwargs, &empty, &empty)
    };
    assert_eq!(read("sum", "null")?, [None]);
    assert_eq!(read("sum", "zero")?, [Some(0.0)]);
    assert_eq!(read("count", "null")?, [Some(0.0)]);
    assert_eq!(read("mean", "zero")?, [None]);
    Ok(())
}

#[test]
fn a_null_value_or_index_drops_its_pair_and_a_null_row_stays_null_whatever_empty_says() -> Result {
    let gap = [Some(1.0), None, Some(3.0)];
    let ones = [Some(1.0); 3];
    let values = nullable("v", &[Some(&gap), Some(&ones), None]);
    let indices = nullable(
        "i",
        &[
            Some(&ones),
            Some(&[None; 3]),
            Some(&ones),
        ],
    );
    let count = json!({ "aggregation": "count", "empty": "zero" });
    assert_eq!(
        aggregated(count, &values, &indices)?,
        [Some(2.0), Some(0.0), None]
    );
    let sum = json!({ "aggregation": "sum", "empty": "zero" });
    assert_eq!(
        aggregated(sum, &values, &indices)?,
        [Some(4.0), Some(0.0), None]
    );
    Ok(())
}

#[test]
fn value_and_index_lists_of_two_lengths_are_refused_with_both_lengths() -> Result {
    let kwargs = json!({ "aggregation": "mean", "empty": "null" });
    let values = lists("v", &[&[1.0, 2.0, 3.0]]);
    let indices = lists("i", &[&[0.0, 1.0]]);
    let refused = aggregated(kwargs, &values, &indices).map_err(|error| error.to_string());
    let why = "agg_slices: value and index lists differ in length (3 vs 2)";
    assert_eq!(refused, Err(why.to_string()));
    Ok(())
}

#[test]
fn agg_slices_takes_exactly_two_inputs() -> Result {
    let kernel = kernel(json!({ "aggregation": "mean", "empty": "null" }))?;
    let values = lists("v", &[&[1.0]]);
    let refused = kernel
        .call(&[values])
        .map_err(|error| error.to_string());
    assert_eq!(
        refused
            .err()
            .as_deref(),
        Some("agg_slices expects exactly 2 inputs, got 1")
    );
    Ok(())
}
