//! `agg_slices` inside a query: the planned dtype, literals, chunks, and both engines.

use polaroid_utils::AggSlices;
use polars::prelude::*;
use serde_json::{Value, json};

use super::aggregated;
use crate::columns::{array_dtype, list_dtype, lists};
use crate::results::floats;
use crate::{ENGINES, Result, collected, expr, kernel};

/// Returns the expression of `agg_slices` with `kwargs` over the column `v` and `indices`.
fn agg_slices(
    kwargs: Value,
    indices: Expr,
) -> Result<Expr> {
    Ok(expr(kernel::<AggSlices>(kwargs)?, &[col("v"), indices]))
}

/// Returns the frame of the value column `values` and the index column `indices`.
fn frame(
    values: Series,
    indices: Series,
) -> Result<LazyFrame> {
    let columns = vec![
        values.into_column(),
        indices.into_column(),
    ];
    Ok(DataFrame::new_infer_height(columns)?.lazy())
}

/// Returns the column `name` of `plan`, collected by `engine`, as floats.
fn column_of(
    plan: &LazyFrame,
    engine: Engine,
    name: &str,
) -> Result<Vec<Option<f64>>> {
    let rows = collected(plan.clone(), engine)?;
    floats(
        rows.column(name)?
            .as_materialized_series(),
    )
}

#[test]
fn in_a_query_the_planned_dtype_is_the_dtype_of_the_rows_in_both_engines() -> Result {
    let values = lists("v", &[&[1.0, 2.0], &[3.0, 5.0]]).cast(&list_dtype(DataType::Float32))?;
    let indices = lists("i", &[&[0.0, 1.0], &[0.0, 1.0]]).cast(values.dtype())?;
    let mean = json!({ "aggregation": "mean", "empty": "null" });
    let count = json!({ "aggregation": "count", "empty": "null" });
    let plan = frame(values, indices)?.select([
        agg_slices(mean, col("i"))?.alias("mean"),
        agg_slices(count, col("i"))?.alias("count"),
    ]);
    let planned = plan
        .clone()
        .collect_schema()?;
    for engine in ENGINES {
        let got = collected(plan.clone(), engine)?;
        assert_eq!(got.schema(), &planned);
        assert_eq!(column_of(&plan, engine, "mean")?, [Some(1.5), Some(4.0)]);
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
    let one = lists("v", &[&[1.0, 2.0]]);
    assert_eq!(aggregated(kwargs.clone(), &one, &three)?, [Some(1.5); 3]);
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
    let plan = frame.select([agg_slices(mean, lit(index).first())?.alias("mean")]);
    let in_memory = collected(plan.clone(), Engine::InMemory)?;
    let streaming = collected(plan.clone(), Engine::Streaming)?;
    assert!(in_memory.equals_missing(&streaming));
    let means = column_of(&plan, Engine::InMemory, "mean")?;
    assert_eq!(means.get(1999), Some(&Some(1999.5)));
    Ok(())
}

#[test]
fn an_array_column_and_an_array_literal_give_one_value_per_row_in_both_engines() -> Result {
    let two = array_dtype(DataType::Float64, 2);
    let values = lists("v", &[&[1.0, 2.0], &[3.0, 4.0]]).cast(&two)?;
    let index = lists("i", &[&[0.0, 1.0]]).cast(&two)?;
    let rows = DataFrame::new_infer_height(vec![values.into_column()])?.lazy();
    let at_one = json!({ "aggregation": "sum", "slices_include": [[1, 1]], "empty": "null" });
    let plan = rows.select([agg_slices(
        at_one,
        lit(index).first(),
    )?]);
    for engine in ENGINES {
        assert_eq!(column_of(&plan, engine, "v")?, [Some(2.0), Some(4.0)]);
    }
    Ok(())
}

#[test]
fn two_arrays_of_different_widths_are_refused_when_the_query_is_planned() -> Result {
    let values = lists("v", &[&[1.0, 2.0, 3.0]]).cast(&array_dtype(DataType::Float64, 3))?;
    let indices = lists("i", &[&[1.0, 2.0]]).cast(&array_dtype(DataType::Float64, 2))?;
    let mean = json!({ "aggregation": "mean", "empty": "null" });
    let refused = frame(values, indices)?
        .select([agg_slices(mean, col("i"))?])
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
fn lists_of_two_lengths_in_rows_of_two_chunks_fail_a_query_with_the_same_text_in_both_engines()
-> Result {
    let mut values = lists("v", &[&[1.0, 2.0]]);
    values.append(&lists("v", &[&[1.0, 2.0, 3.0]]))?;
    let indices = lists("i", &[&[0.0, 1.0], &[0.0, 1.0]]);
    let mean = json!({ "aggregation": "mean", "empty": "null" });
    let plan = frame(values, indices)?.select([agg_slices(mean, col("i"))?]);
    for engine in ENGINES {
        let why = collected(plan.clone(), engine)
            .err()
            .map(|error| error.to_string())
            .unwrap_or_default();
        let text = "agg_slices: value and index lists differ in length (3 vs 2)";
        assert!(why.contains(text), "{why}");
    }
    Ok(())
}

#[test]
fn empty_zero_gives_what_explode_filter_and_sum_give() -> Result {
    let values = lists("v", &[&[1.0, 2.0, 3.0]]);
    let indices = lists("i", &[&[0.0, 1.0, 2.0]]);
    let rows = frame(values.clone(), indices.clone())?;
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
        let sums = column_of(&exploded, Engine::InMemory, "v")?;
        let kwargs = json!({ "aggregation": "sum", "slices_include": [[lo, hi]], "empty": "zero" });
        assert_eq!(aggregated(kwargs, &values, &indices)?, sums);
    }
    Ok(())
}
