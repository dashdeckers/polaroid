//! The kernel `agg_lists`: per group one list, each position a statistic of that position's values.

mod arithmetic;
mod dtypes;
mod missing;
mod queries;
mod strict;

use polaroid_plugin::Kernel;
use polaroid_utils::AggLists;
use polars::prelude::*;
use serde_json::{Value, json};

use crate::columns::{lists, nullable};
use crate::results::{agree, list_at};
use crate::{Result, expr, kernel};

/// Returns the kwargs of `aggregation` over `list_length` positions, as Python sends them.
fn kwargs(
    list_length: usize,
    aggregation: &str,
) -> Value {
    json!({
        "list_length": list_length,
        "aggregation": aggregation,
        "empty": "null",
        "strict": true,
    })
}

/// Returns the one list the kernel of `kwargs` makes of the rows of `group`, as floats.
fn aggregated(
    kwargs: Value,
    group: &Series,
) -> Result<Vec<Option<f64>>> {
    let column = kernel::<AggLists>(kwargs)?.call(std::slice::from_ref(group))?;
    list_at(&column, 0)
}

/// Returns the expression of `agg_lists` with `kwargs` over `input`.
fn agg_lists(
    kwargs: Value,
    input: Expr,
) -> Result<Expr> {
    Ok(expr(kernel::<AggLists>(kwargs)?, &[input]))
}

/// Returns a frame of the key `g`, the row number `w`, and the lists `v` cast to `dtype`.
fn frame(
    keys: &[i32],
    rows: &[&[f64]],
    dtype: &DataType,
) -> Result<LazyFrame> {
    let rows = DataFrame::new_infer_height(vec![
        Column::new("g".into(), keys),
        lists("v", rows)
            .cast(dtype)?
            .into_column(),
    ])?;
    Ok(rows
        .lazy()
        .with_row_index("w", None))
}

#[test]
fn element_n_of_the_result_is_the_aggregation_of_element_n_of_every_list_in_the_group() -> Result {
    let group = nullable(
        "v",
        &[
            Some(&[
                Some(1.0),
                None,
                Some(f64::NAN),
            ]),
            Some(&[
                Some(3.0),
                Some(4.0),
                Some(5.0),
            ]),
        ],
    );
    let mean = aggregated(kwargs(3, "mean"), &group)?;
    let poisoned = [
        Some(2.0),
        Some(4.0),
        Some(f64::NAN),
    ];
    assert!(agree(&mean, &poisoned), "{mean:?}");
    let count = aggregated(kwargs(3, "count"), &group)?;
    assert_eq!(
        count,
        [
            Some(2.0),
            Some(1.0),
            Some(2.0)
        ]
    );
    let delta = aggregated(kwargs(3, "delta"), &group)?;
    assert_eq!(
        delta,
        [
            Some(2.0),
            Some(0.0),
            Some(0.0)
        ]
    );
    Ok(())
}

#[test]
fn rows_shorter_than_list_length_contribute_nulls_at_the_missing_positions() -> Result {
    let group = lists("v", &[&[1.0, 2.0], &[3.0], &[]]);
    let mean = aggregated(kwargs(3, "mean"), &group)?;
    assert_eq!(mean, [Some(2.0), Some(2.0), None]);
    let count = aggregated(kwargs(3, "count"), &group)?;
    assert_eq!(
        count,
        [
            Some(2.0),
            Some(1.0),
            Some(0.0)
        ]
    );
    Ok(())
}
