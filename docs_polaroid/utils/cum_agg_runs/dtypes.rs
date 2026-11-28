//! The dtypes of `cum_agg_runs`: floats and a Boolean gate in, the container of the values out.

use polaroid_plugin::Kernel;
use polaroid_utils::CumAggRuns;
use polars::prelude::*;
use serde_json::{Value, json};

use crate::columns::{array_dtype, list_dtype, nullable};
use crate::results::list_at;
use crate::{AGGREGATIONS, Result, kernel, refused};

/// Returns the kwargs of `aggregation` with nulls outside the runs.
fn kwargs(aggregation: &str) -> Value {
    json!({ "aggregation": aggregation, "outside": "null" })
}

/// Returns the values `1 2 3 4` and the gates `true true false true`, each cast to its dtype.
fn inputs(
    values: &DataType,
    gates: &DataType,
) -> Result<[Series; 2]> {
    let four = [
        Some(1.0),
        Some(2.0),
        Some(3.0),
        Some(4.0),
    ];
    let open = [
        Some(true),
        Some(true),
        Some(false),
        Some(true),
    ];
    Ok([
        nullable("v", &[Some(&four)]).cast(values)?,
        nullable("g", &[Some(&open)]).cast(gates)?,
    ])
}

#[test]
fn float32_values_give_float32_and_count_gives_uint32_for_either_float() -> Result {
    let gates = list_dtype(DataType::Boolean);
    for inner in [
        DataType::Float32,
        DataType::Float64,
    ] {
        let inputs = inputs(&list_dtype(inner.clone()), &gates)?;
        let fields = inputs
            .iter()
            .map(|input| {
                Field::new(
                    "s".into(),
                    input
                        .dtype()
                        .clone(),
                )
            })
            .collect::<Vec<_>>();
        for aggregation in AGGREGATIONS {
            let kernel = kernel::<CumAggRuns>(kwargs(aggregation))?;
            let expected = match aggregation {
                "count" => list_dtype(DataType::UInt32),
                _ => list_dtype(inner.clone()),
            };
            assert_eq!(
                kernel
                    .field(&fields)?
                    .dtype,
                expected,
                "{aggregation}"
            );
            assert_eq!(
                kernel
                    .call(&inputs)?
                    .dtype(),
                &expected,
                "{aggregation}"
            );
        }
    }
    let count = kernel::<CumAggRuns>(kwargs("count"))?
        .call(&inputs(&list_dtype(DataType::Float32), &gates)?)?;
    assert_eq!(
        list_at(&count, 0)?,
        [
            Some(1.0),
            Some(2.0),
            None,
            Some(1.0)
        ]
    );
    Ok(())
}

#[test]
fn integer_values_and_a_gate_that_is_not_boolean_are_refused_at_plan_time() -> Result {
    let ints = [
        list_dtype(DataType::Int64),
        list_dtype(DataType::Boolean),
    ];
    let why =
        "cum_agg_runs: value_column must have a Float32 or Float64 inner dtype, got list[i64]";
    assert_eq!(
        refused::<CumAggRuns>(kwargs("sum"), &ints)?.as_deref(),
        Some(why)
    );
    let floats = [
        list_dtype(DataType::Float64),
        list_dtype(DataType::Float64),
    ];
    let why = "cum_agg_runs: gate_column must have a Boolean inner dtype, got list[f64]";
    assert_eq!(
        refused::<CumAggRuns>(kwargs("sum"), &floats)?.as_deref(),
        Some(why)
    );
    Ok(())
}

#[test]
fn the_output_has_the_container_of_the_values_whatever_the_gate_and_gives_what_a_list_gives()
-> Result {
    let list = |inner| list_dtype(inner);
    let array = |inner| array_dtype(inner, 4);
    let cases = [
        (
            array(DataType::Float64),
            list(DataType::Boolean),
            "sum",
            array(DataType::Float64),
        ),
        (
            list(DataType::Float64),
            array(DataType::Boolean),
            "sum",
            list(DataType::Float64),
        ),
        (
            array(DataType::Float32),
            array(DataType::Boolean),
            "sum",
            array(DataType::Float32),
        ),
        (
            array(DataType::Float64),
            array(DataType::Boolean),
            "count",
            array(DataType::UInt32),
        ),
    ];
    for (values, gates, aggregation, expected) in cases {
        let kernel = kernel::<CumAggRuns>(kwargs(aggregation))?;
        let got = kernel.call(&inputs(&values, &gates)?)?;
        assert_eq!(got.dtype(), &expected, "{values} {gates}");
        let lists = kernel.call(&inputs(&list(DataType::Float64), &list(DataType::Boolean))?)?;
        assert_eq!(list_at(&got, 0)?, list_at(&lists, 0)?, "{values} {gates}");
    }
    Ok(())
}

#[test]
fn two_arrays_of_different_widths_are_refused_at_plan_time() -> Result {
    let dtypes = [
        array_dtype(DataType::Float64, 2),
        array_dtype(DataType::Boolean, 3),
    ];
    let why = "cum_agg_runs: value and gate Arrays must have equal widths, got 2 and 3";
    assert_eq!(
        refused::<CumAggRuns>(kwargs("sum"), &dtypes)?.as_deref(),
        Some(why)
    );
    Ok(())
}

#[test]
fn a_zero_width_array_is_refused_at_plan_time_as_values_or_as_gates() -> Result {
    let why = |input: &str, dtype: &str| {
        format!(
            "cum_agg_runs: {input}_column: zero-width Arrays are not supported (polars panics \
            when slicing them); use a List column for zero-length rows, got {dtype}"
        )
    };
    let values = [
        array_dtype(DataType::Float64, 0),
        array_dtype(DataType::Boolean, 2),
    ];
    let refusal = refused::<CumAggRuns>(kwargs("sum"), &values)?;
    assert_eq!(refusal, Some(why("value", "array[f64, 0]")));
    let gates = [
        array_dtype(DataType::Float64, 2),
        array_dtype(DataType::Boolean, 0),
    ];
    let refusal = refused::<CumAggRuns>(kwargs("sum"), &gates)?;
    assert_eq!(refusal, Some(why("gate", "array[bool, 0]")));
    Ok(())
}
