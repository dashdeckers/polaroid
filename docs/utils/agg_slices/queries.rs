//! `agg_slices` inside a query: the planned dtype, literals, chunks, and both engines.

use polaroid_utils::AggSlices;
use polars::prelude::*;
use serde_json::json;

use super::{aggregated, kernel};
use crate::{Result, collected, expr, floats, lists};

/// Returns the expression of `agg_slices` with `kwargs` over the columns `v` and `i`.
fn agg_slices(kwargs: serde_json::Value) -> Result<Expr> {
    let kernel: AggSlices = kernel(kwargs)?;
    Ok(expr(kernel, &[col("v"), col("i")]))
}

#[test]
fn in_a_query_the_planned_dtype_is_the_dtype_of_the_rows_in_both_engines() -> Result {
    let values = lists("v", &[&[1.0, 2.0], &[3.0, 5.0]])
        .cast(&DataType::List(Box::new(DataType::Float32)))?;
    let indices = lists("i", &[&[0.0, 1.0], &[0.0, 1.0]]).cast(values.dtype())?;
    let rows = DataFrame::new_infer_height(vec![
        values.into_column(),
        indices.into_column(),
    ])?;
    let mean = agg_slices(json!({ "aggregation": "mean", "empty": "null" }))?.alias("mean");
    let count = agg_slices(json!({ "aggregation": "count", "empty": "null" }))?.alias("count");
    let plan = rows
        .lazy()
        .select([mean, count]);
    let planned = plan
        .clone()
        .collect_schema()?;
    for engine in [
        Engine::InMemory,
        Engine::Streaming,
    ] {
        let got = collected(plan.clone(), engine)?;
        assert_eq!(got.schema(), &planned);
        assert_eq!(
            floats(
                got.column("mean")?
                    .as_materialized_series()
            )?,
            [Some(1.5), Some(4.0)]
        );
    }
    assert_eq!(planned.get("count"), Some(&DataType::UInt32));
    Ok(())
}

#[test]
fn an_input_of_one_row_is_broadcast_over_the_rows_of_the_other() -> Result {
    let kwargs = json!({ "aggregation": "mean", "empty": "null" });
    let values = lists("v", &[&[1.0, 2.0], &[3.0, 4.0]]);
    let indices = lists("i", &[&[0.0, 1.0]]);
    assert_eq!(
        aggregated(kwargs.clone(), &values, &indices)?,
        [Some(1.5), Some(3.5)]
    );
    let three = lists(
        "i",
        &[
            &[0.0, 1.0],
            &[0.0, 1.0],
            &[0.0, 1.0],
        ],
    );
    let refused = aggregated(kwargs, &values, &three).map_err(|error| error.to_string());
    let why = "agg_slices: all inputs must have length 3 or 1 (got 2)";
    assert_eq!(refused, Err(why.to_string()));
    Ok(())
}

#[test]
fn a_query_gives_the_same_rows_in_memory_and_streaming() -> Result {
    let rows = (0..2000)
        .map(|i| {
            [
                f64::from(i),
                f64::from(i) + 1.0,
            ]
        })
        .collect::<Vec<_>>();
    let rows = rows
        .iter()
        .map(|row| &row[..])
        .collect::<Vec<_>>();
    let values = lists("v", &rows).into_column();
    let index = lists("i", &[&[0.0, 1.0]]);
    let frame = DataFrame::new_infer_height(vec![values])?.lazy();
    let mean = json!({ "aggregation": "mean", "empty": "null" });
    let kernel: AggSlices = kernel(mean)?;
    let plan = frame.select([expr(kernel, &[col("v"), lit(index).first()]).alias("mean")]);
    let in_memory = collected(plan.clone(), Engine::InMemory)?;
    let streaming = collected(plan, Engine::Streaming)?;
    assert!(in_memory.equals_missing(&streaming));
    let means = floats(
        in_memory
            .column("mean")?
            .as_materialized_series(),
    )?;
    assert_eq!(means.get(1999), Some(&Some(1999.5)));
    Ok(())
}

#[test]
fn two_arrays_of_different_widths_are_refused_when_the_query_is_planned() -> Result {
    let values =
        lists("v", &[&[1.0, 2.0, 3.0]]).cast(&DataType::Array(Box::new(DataType::Float64), 3))?;
    let indices =
        lists("i", &[&[1.0, 2.0]]).cast(&DataType::Array(Box::new(DataType::Float64), 2))?;
    let rows = DataFrame::new_infer_height(vec![
        values.into_column(),
        indices.into_column(),
    ])?;
    let mean = agg_slices(json!({ "aggregation": "mean", "empty": "null" }))?;
    let refused = rows
        .lazy()
        .select([mean])
        .collect_schema()
        .map_err(|error| error.to_string());
    let why = refused
        .err()
        .unwrap_or_default();
    assert!(
        why.contains("value and index Arrays must have equal widths, got 3 and 2"),
        "{why}"
    );
    Ok(())
}

#[test]
fn rows_in_many_chunks_are_read_as_one_column() -> Result {
    let mut values = lists("v", &[&[1.0, 2.0]]);
    values.append(&lists("v", &[&[3.0, 4.0, 5.0]]))?;
    assert_eq!(values.n_chunks(), 2);
    let kwargs = json!({ "aggregation": "sum", "slices_include": [[1, 2]], "empty": "null" });
    let indices = lists("i", &[&[0.0, 1.0], &[0.0, 1.0, 2.0]]);
    assert_eq!(
        aggregated(kwargs, &values, &indices)?,
        [Some(2.0), Some(9.0)]
    );
    Ok(())
}

#[test]
fn empty_zero_gives_what_explode_filter_and_sum_give() -> Result {
    let values = lists("v", &[&[1.0, 2.0, 3.0]]);
    let indices = lists("i", &[&[0.0, 1.0, 2.0]]);
    let columns = vec![
        values
            .clone()
            .into_column(),
        indices
            .clone()
            .into_column(),
    ];
    let rows = DataFrame::new_infer_height(columns)?.lazy();
    let options = ExplodeOptions {
        empty_as_null: true,
        keep_nulls: true,
    };
    for (lo, hi) in [(0.0, 1.0), (100.0, 200.0)] {
        let inside = col("i")
            .gt_eq(lit(lo))
            .and(col("i").lt_eq(lit(hi)));
        let exploded = rows
            .clone()
            .with_row_index("row", None)
            .explode(cols(["v", "i"]), options)
            .group_by([col("row")])
            .agg([col("v")
                .filter(inside)
                .sum()]);
        let exploded = collected(exploded, Engine::InMemory)?;
        let sums = floats(
            exploded
                .column("v")?
                .as_materialized_series(),
        )?;
        let kwargs = json!({ "aggregation": "sum", "slices_include": [[lo, hi]], "empty": "zero" });
        assert_eq!(aggregated(kwargs, &values, &indices)?, sums);
    }
    Ok(())
}
