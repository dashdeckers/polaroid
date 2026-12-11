//! The dtypes of `agg_slices`: the result's dtype, Lists and Arrays, and what plan time refuses.

use polaroid_plugin::Kernel;
use polaroid_utils::AggSlices;
use polars::prelude::*;
use serde_json::json;

use super::aggregated;
use crate::columns::{array_dtype, list_dtype, lists, nullable};
use crate::results::same;
use crate::{AGGREGATIONS, Result, kernel};

/// Returns the dtype of `aggregation` at plan time for inputs of `values` and `indices`.
fn planned(
    aggregation: &str,
    values: &DataType,
    indices: &DataType,
) -> Result<DataType> {
    let kernel = kernel::<AggSlices>(json!({ "aggregation": aggregation, "empty": "null" }))?;
    let fields = [
        Field::new("v".into(), values.clone()),
        Field::new("i".into(), indices.clone()),
    ];
    Ok(kernel
        .field(&fields)?
        .dtype)
}

/// Returns why plan time refuses inputs of `values` and `indices`, or None if it does not.
fn refused(
    values: &DataType,
    indices: &DataType,
) -> Option<String> {
    planned("count", values, indices)
        .err()
        .map(|error| error.to_string())
}

#[test]
fn the_result_has_the_float_dtype_of_the_values_and_count_has_uint32() -> Result {
    for inner in [
        DataType::Float32,
        DataType::Float64,
    ] {
        let values = lists("v", &[&[1.0, 2.0, 4.0]]).cast(&list_dtype(inner.clone()))?;
        for aggregation in AGGREGATIONS {
            let kernel =
                kernel::<AggSlices>(json!({ "aggregation": aggregation, "empty": "null" }))?;
            let column = kernel.call(&[values.clone(), values.clone()])?;
            let dtype = planned(aggregation, values.dtype(), values.dtype())?;
            let expected = if aggregation == "count" {
                DataType::UInt32
            } else {
                inner.clone()
            };
            assert_eq!(
                (column.dtype(), &dtype),
                (&expected, &expected),
                "{aggregation}"
            );
        }
    }
    Ok(())
}

#[test]
fn float32_values_are_aggregated_in_f64_and_rounded_once() -> Result {
    // adding 1.0 to 2^24 in f32 loses it, so a mean summed in f32 would give 16777216 / 9
    let mut values = vec![16_777_216.0];
    values.extend([1.0; 8]);
    let values = lists("v", &[&values]).cast(&list_dtype(DataType::Float32))?;
    let kwargs = json!({ "aggregation": "mean", "empty": "null" });
    assert_eq!(aggregated(kwargs, &values, &values)?, [Some(1_864_136.0)]);
    Ok(())
}

#[test]
fn an_inner_dtype_that_is_not_a_float_is_refused_at_plan_time_naming_the_input() {
    let float = list_dtype(DataType::Float64);
    let others = [
        DataType::Int8,
        DataType::UInt16,
        DataType::Int64,
        DataType::Int128,
        DataType::Boolean,
        DataType::String,
        DataType::Date,
        DataType::Datetime(TimeUnit::Milliseconds, None),
        DataType::Struct(vec![Field::new(
            "x".into(),
            DataType::Float64,
        )]),
    ];
    let ints = array_dtype(DataType::Int64, 2);
    for other in others
        .map(list_dtype)
        .into_iter()
        .chain([ints])
    {
        let why = format!("must have a Float32 or Float64 inner dtype, got {other}");
        let value = format!("agg_slices: value_column {why}");
        assert_eq!(refused(&other, &float), Some(value));
        assert_eq!(
            refused(&float, &other),
            Some(format!("agg_slices: index_column {why}"))
        );
    }
}

#[test]
fn a_column_that_is_not_a_list_or_an_array_is_refused() {
    let why = "agg_slices: value_column must be a List or Array column, got f64";
    assert_eq!(
        refused(&DataType::Float64, &list_dtype(DataType::Float64)),
        Some(why.into())
    );
}

#[test]
fn a_zero_width_array_is_refused_at_any_depth_in_either_input() {
    let zero = array_dtype(DataType::Float64, 0);
    let float = array_dtype(DataType::Float64, 2);
    let cases = [
        (zero.clone(), float.clone()),
        (float.clone(), zero.clone()),
        (array_dtype(zero.clone(), 2), float.clone()),
        (list_dtype(zero), float),
    ];
    for (values, indices) in cases {
        let why = refused(&values, &indices).unwrap_or_default();
        assert!(why.contains("zero-width Arrays are not supported"), "{why}");
    }
}

#[test]
fn two_arrays_of_different_widths_are_refused_and_a_list_beside_an_array_is_not() -> Result {
    let three = array_dtype(DataType::Float64, 3);
    let two = array_dtype(DataType::Float64, 2);
    let why = "agg_slices: value and index Arrays must have equal widths, got 3 and 2";
    assert_eq!(refused(&three, &two), Some(why.into()));
    assert_eq!(refused(&three, &list_dtype(DataType::Float64)), None);
    let values = lists("v", &[&[1.0, 2.0, 3.0]]).cast(&three)?;
    let indices = lists("i", &[&[0.0, 1.0]]).cast(&two)?;
    let sum = json!({ "aggregation": "sum", "empty": "null" });
    let called = aggregated(sum, &values, &indices).map_err(|error| error.to_string());
    assert_eq!(
        called
            .err()
            .as_deref(),
        Some(why)
    );
    Ok(())
}

#[test]
fn arrays_give_what_lists_give_and_the_result_is_one_value_per_row() -> Result {
    let first = [
        Some(1.0),
        None,
        Some(3.0),
        Some(4.0),
    ];
    let values = nullable(
        "v",
        &[
            Some(&first),
            Some(&[
                Some(3.0),
                Some(4.0),
                Some(1.0),
                Some(0.0),
            ]),
        ],
    );
    let indices = lists("i", &[&[0.0, 1.0, 2.0, 3.0]]);
    let array = array_dtype(DataType::Float64, 4);
    let (array_values, array_indices) = (values.cast(&array)?, indices.cast(&array)?);
    for aggregation in AGGREGATIONS {
        let kwargs = json!({ "aggregation": aggregation, "empty": "null" });
        let from_lists = aggregated(kwargs.clone(), &values, &indices)?;
        let from_arrays = aggregated(kwargs, &array_values, &array_indices)?;
        let agree = from_lists
            .iter()
            .zip(&from_arrays)
            .all(|(list, array)| same(*list, *array));
        assert!(
            agree,
            "{aggregation}: {from_lists:?} against {from_arrays:?}"
        );
    }
    assert_eq!(planned("mean", &array, &array)?, DataType::Float64);
    let count = json!({ "aggregation": "count", "empty": "null" });
    assert_eq!(
        aggregated(count, &array_values, &array_indices)?,
        [Some(3.0), Some(4.0)]
    );
    Ok(())
}
