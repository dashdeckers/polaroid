//! Missing data in `agg_lists`: null rows, empty groups, the `empty` switch, and NaN.

use polaroid_utils::{AggSlices, Kernel};
use polars::prelude::*;
use serde_json::json;

use super::{aggregated, agree, kwargs};
use crate::{Result, floats, lists, nullable};

#[test]
fn a_null_row_adds_nothing_and_a_group_of_null_rows_has_no_values_at_any_position() -> Result {
    let group = nullable(
        "v",
        &[
            Some(&[Some(1.0), Some(2.0)]),
            None,
            Some(&[Some(3.0), Some(4.0)]),
        ],
    );
    let mean = aggregated(kwargs(2, "mean"), &group)?;
    assert_eq!(mean, [Some(2.0), Some(3.0)]);
    let nulls = nullable("v", &[None, None]).cast(group.dtype())?;
    assert_eq!(aggregated(kwargs(2, "mean"), &nulls)?, [None, None]);
    let count = aggregated(kwargs(2, "count"), &nulls)?;
    assert_eq!(count, [Some(0.0), Some(0.0)]);
    Ok(())
}

#[test]
fn an_empty_group_gives_list_length_positions_with_no_values_never_a_null_list() -> Result {
    let none = lists("v", &[]).cast(&DataType::List(Box::new(DataType::Float64)))?;
    assert_eq!(none.len(), 0);
    assert_eq!(aggregated(kwargs(2, "mean"), &none)?, [None, None]);
    let count = aggregated(kwargs(2, "count"), &none)?;
    assert_eq!(count, [Some(0.0), Some(0.0)]);
    let mut zero = kwargs(2, "sum");
    zero["empty"] = json!("zero");
    assert_eq!(aggregated(zero, &none)?, [Some(0.0), Some(0.0)]);
    Ok(())
}

#[test]
fn the_sum_of_a_position_with_no_values_follows_empty() -> Result {
    let group = nullable(
        "v",
        &[
            Some(&[Some(1.0), None]),
            Some(&[Some(2.0), None]),
        ],
    );
    assert_eq!(aggregated(kwargs(2, "sum"), &group)?, [Some(3.0), None]);
    let mut zero = kwargs(2, "sum");
    zero["empty"] = json!("zero");
    let sums = aggregated(zero, &group)?;
    assert!(
        agree(&sums, &[Some(3.0), Some(0.0)]),
        "the sum of none is +0.0"
    );
    Ok(())
}

#[test]
fn down_a_group_agg_lists_gives_what_agg_slices_gives_along_a_row_for_every_aggregation() -> Result
{
    let aggregations = [
        "sum", "mean", "median", "std", "min", "max", "delta", "count",
    ];
    let samples: [&[Option<f64>]; 3] = [
        &[
            Some(1.0),
            None,
            Some(f64::NAN),
            Some(3.0),
            Some(-0.0),
        ],
        &[None, None],
        &[],
    ];
    for sample in samples {
        let row = nullable("v", &[Some(sample)]);
        let indices = (0..sample.len())
            .map(|i| i as f64)
            .collect::<Vec<_>>();
        let indices = lists("i", &[&indices]);
        let singles = sample
            .iter()
            .map(|value| [*value])
            .collect::<Vec<_>>();
        let rows = singles
            .iter()
            .map(|single| Some(&single[..]))
            .collect::<Vec<_>>();
        let group = nullable("v", &rows).cast(row.dtype())?;
        for aggregation in aggregations {
            for empty in ["null", "zero"] {
                let slices = json!({ "aggregation": aggregation, "empty": empty });
                let slices: AggSlices = serde_json::from_value(slices)?;
                let along = floats(&slices.call(&[row.clone(), indices.clone()])?)?;
                let mut down = kwargs(1, aggregation);
                down["empty"] = json!(empty);
                let down = aggregated(down, &group)?;
                let pair = format!("{aggregation} {empty}: {down:?} against {along:?}");
                assert!(agree(&down, &along), "{pair}");
            }
        }
    }
    Ok(())
}
