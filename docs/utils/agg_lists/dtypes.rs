//! The dtypes of `agg_lists`: the result's dtype and container, Arrays, and what plan time refuses.

use polaroid_utils::Kernel;
use polars::prelude::*;
use serde_json::json;

use super::{aggregated, kernel, kwargs, list_at};
use crate::{Result, lists};

const AGGREGATIONS: [&str; 8] = [
    "sum", "mean", "median", "std", "min", "max", "delta", "count",
];

/// Returns the dtype of `aggregation` over `list_length` positions at plan time for `dtype`.
fn planned(
    list_length: usize,
    aggregation: &str,
    dtype: &DataType,
) -> Result<DataType> {
    let field = Field::new("v".into(), dtype.clone());
    Ok(kernel(kwargs(list_length, aggregation))?
        .field(&[field])?
        .dtype)
}

/// Returns why plan time refuses `dtype` for `list_length` positions, or None if it does not.
fn refused(
    list_length: usize,
    dtype: &DataType,
) -> Option<String> {
    planned(list_length, "mean", dtype)
        .err()
        .map(|error| error.to_string())
}

/// Returns the List dtype of `inner`.
fn list(inner: DataType) -> DataType {
    DataType::List(Box::new(inner))
}

/// Returns the Array dtype of `inner` with `width` values.
fn array(
    inner: DataType,
    width: usize,
) -> DataType {
    DataType::Array(Box::new(inner), width)
}

#[test]
fn the_result_is_in_the_inputs_container_with_its_float_dtype_and_count_has_uint32() -> Result {
    for inner in [
        DataType::Float32,
        DataType::Float64,
    ] {
        for container in [
            list(inner.clone()),
            array(inner.clone(), 2),
        ] {
            let group = lists("v", &[&[1.0, 2.0], &[3.0, 5.0]]).cast(&container)?;
            for aggregation in AGGREGATIONS {
                let column = kernel(kwargs(2, aggregation))?.call(std::slice::from_ref(&group))?;
                let values = if aggregation == "count" {
                    DataType::UInt32
                } else {
                    inner.clone()
                };
                let expected = match container {
                    DataType::Array(..) => array(values, 2),
                    _ => list(values),
                };
                let dtype = planned(2, aggregation, &container)?;
                assert_eq!(
                    (column.dtype(), &dtype),
                    (&expected, &expected),
                    "{aggregation}"
                );
                assert_eq!(column.len(), 1);
            }
        }
    }
    Ok(())
}

#[test]
fn an_array_gives_what_the_same_list_gives() -> Result {
    let group = lists("v", &[&[1.0, 2.0], &[3.0, 4.0]]);
    let arrays = group.cast(&array(DataType::Float64, 2))?;
    for aggregation in AGGREGATIONS {
        assert_eq!(
            aggregated(kwargs(2, aggregation), &arrays)?,
            aggregated(kwargs(2, aggregation), &group)?,
            "{aggregation}"
        );
    }
    assert_eq!(
        aggregated(kwargs(2, "mean"), &arrays)?,
        [Some(2.0), Some(3.0)]
    );
    Ok(())
}

#[test]
fn an_array_must_be_as_wide_as_list_length_with_or_without_strict() -> Result {
    let why = "agg_lists: list_length=3 does not match the Array width 2";
    let two = array(DataType::Float64, 2);
    assert_eq!(refused(3, &two).as_deref(), Some(why));
    let mut lenient = kwargs(3, "mean");
    lenient["strict"] = json!(false);
    let group = lists("v", &[&[1.0, 2.0]]).cast(&two)?;
    let called = kernel(lenient)?
        .call(&[group])
        .map_err(|error| error.to_string());
    assert_eq!(
        called
            .err()
            .as_deref(),
        Some(why)
    );
    Ok(())
}

#[test]
fn float32_positions_are_aggregated_in_f64_and_rounded_once() -> Result {
    // in f32, 2^24 + 1.0 is 2^24 again; Polars' own f32 sum of this group is 16777324
    let mut rows = vec![[16_777_216.0]];
    rows.extend([[1.0]; 128]);
    let rows = rows
        .iter()
        .map(|row| &row[..])
        .collect::<Vec<_>>();
    let group = lists("v", &rows).cast(&list(DataType::Float32))?;
    let column = kernel(kwargs(1, "sum"))?.call(&[group])?;
    assert_eq!(list_at(&column, 0)?, [Some(16_777_344.0)]);
    Ok(())
}

#[test]
fn an_inner_dtype_that_is_not_a_float_is_refused_at_plan_time_naming_the_input() {
    for other in [
        DataType::Int64,
        DataType::UInt32,
        DataType::Boolean,
        DataType::String,
    ] {
        let other = list(other);
        let why = format!(
            "agg_lists: list_column must have a Float32 or Float64 inner dtype, got {other}"
        );
        assert_eq!(refused(2, &other), Some(why));
    }
    let why = "agg_lists: list_column must be a List or Array column, got f64";
    assert_eq!(refused(2, &DataType::Float64).as_deref(), Some(why));
}

#[test]
fn a_zero_width_array_and_a_list_length_of_zero_are_refused() {
    let zero = array(DataType::Float64, 0);
    let why = refused(1, &zero).unwrap_or_default();
    assert!(why.contains("zero-width Arrays are not supported"), "{why}");
    let why = "agg_lists: list_length must be at least 1, got 0";
    assert_eq!(refused(0, &list(DataType::Float64)).as_deref(), Some(why));
}
