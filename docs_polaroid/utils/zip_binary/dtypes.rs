//! The dtypes of `zip_binary`: Booleans or floats in, the container an Array only of two Arrays.

use polaroid_plugin::Kernel;
use polaroid_utils::ZipBinary;
use polars::prelude::*;
use serde_json::json;

use super::zip;
use crate::columns::{array_dtype, list_dtype, lists, nullable};
use crate::results::list_at;
use crate::{Result, kernel, refused};

/// Returns the output dtype `zip_binary` with `op` plans for operands of `left` and `right`.
fn planned(
    op: &str,
    left: DataType,
    right: DataType,
) -> Result<DataType> {
    let fields = [
        Field::new("a".into(), left),
        Field::new("b".into(), right),
    ];
    Ok(kernel::<ZipBinary>(json!({ "op": op }))?
        .field(&fields)?
        .dtype)
}

#[test]
fn a_comparison_gives_booleans_and_arithmetic_is_float32_only_if_both_operands_are() -> Result {
    let (float32, float64) = (list_dtype(DataType::Float32), list_dtype(DataType::Float64));
    let boolean = list_dtype(DataType::Boolean);
    assert_eq!(planned("le", float32.clone(), float32.clone())?, boolean);
    assert_eq!(planned("and", boolean.clone(), boolean.clone())?, boolean);
    assert_eq!(planned("mul", float32.clone(), float32.clone())?, float32);
    assert_eq!(planned("mul", float32.clone(), float64.clone())?, float64);
    assert_eq!(planned("mul", float64.clone(), float32.clone())?, float64);
    let ones = lists("a", &[&[1.0]]).cast(&float32)?;
    assert_eq!(zip("mul", &ones, &ones)?.dtype(), &float32);
    assert_eq!(zip("le", &ones, &ones)?.dtype(), &boolean);
    Ok(())
}

#[test]
fn an_operand_of_the_wrong_inner_dtype_for_its_operator_is_refused_at_plan_time() -> Result {
    let ints = list_dtype(DataType::Int64);
    let floats = list_dtype(DataType::Float64);
    let flags = list_dtype(DataType::Boolean);
    let int_array = array_dtype(DataType::Int64, 2);
    let cases = [
        (
            "add",
            [&ints, &ints],
            "zip_binary: left_column must have a Float32 or Float64 inner dtype, got list[i64]",
        ),
        (
            "gt",
            [&floats, &ints],
            "zip_binary: right_column must have a Float32 or Float64 inner dtype, got list[i64]",
        ),
        (
            "add",
            [&int_array, &int_array],
            "zip_binary: left_column must have a Float32 or Float64 inner dtype, got array[i64, 2]",
        ),
        (
            "add",
            [&flags, &flags],
            "zip_binary: left_column must have a Float32 or Float64 inner dtype, got list[bool]",
        ),
        (
            "and",
            [&floats, &flags],
            "zip_binary: left_column must have a Boolean inner dtype for 'and'/'or', got list[f64]",
        ),
        (
            "or",
            [&flags, &floats],
            "zip_binary: right_column must have a Boolean inner dtype for 'and'/'or', \
             got list[f64]",
        ),
    ];
    for (op, [left, right], why) in cases {
        let dtypes = [left.clone(), right.clone()];
        assert_eq!(
            refused::<ZipBinary>(json!({ "op": op }), &dtypes)?.as_deref(),
            Some(why)
        );
    }
    Ok(())
}

#[test]
fn two_arrays_give_an_array_and_an_array_beside_a_list_gives_a_list() -> Result {
    let two = |inner| array_dtype(inner, 2);
    let pair = lists("a", &[&[1.0, 2.0]]);
    let other = lists("b", &[&[3.0, 4.0]]);
    let arrays = [
        pair.cast(&two(DataType::Float64))?,
        other.cast(&two(DataType::Float64))?,
    ];
    let sum = zip("add", &arrays[0], &arrays[1])?;
    assert_eq!(sum.dtype(), &two(DataType::Float64));
    assert_eq!(list_at(&sum, 0)?, [Some(4.0), Some(6.0)]);
    assert_eq!(
        zip("le", &arrays[0], &arrays[0])?.dtype(),
        &two(DataType::Boolean)
    );
    let narrow = pair.cast(&two(DataType::Float32))?;
    assert_eq!(
        zip("add", &narrow, &narrow)?.dtype(),
        &two(DataType::Float32)
    );
    let mixed = zip("add", &arrays[0], &other)?;
    assert_eq!(mixed.dtype(), &list_dtype(DataType::Float64));
    assert_eq!(list_at(&mixed, 0)?, [Some(4.0), Some(6.0)]);
    let with_null = nullable(
        "a",
        &[
            Some(&[Some(1.0), Some(2.0)]),
            None,
        ],
    )
    .cast(&two(DataType::Float64))?;
    let doubled = zip("add", &with_null, &with_null)?;
    assert_eq!(list_at(&doubled, 0)?, [Some(2.0), Some(4.0)]);
    assert_eq!(
        doubled
            .is_null()
            .iter()
            .collect::<Vec<_>>(),
        [Some(false), Some(true)]
    );
    Ok(())
}

#[test]
fn two_arrays_of_different_widths_are_refused_at_plan_time_and_a_list_beside_an_array_by_the_row()
-> Result {
    let dtypes = [
        array_dtype(DataType::Float64, 2),
        array_dtype(DataType::Float64, 3),
    ];
    let why = "zip_binary: Array operands must have equal widths, got 2 and 3";
    assert_eq!(
        refused::<ZipBinary>(json!({ "op": "add" }), &dtypes)?.as_deref(),
        Some(why)
    );
    let array = lists("a", &[&[1.0, 2.0]]).cast(&dtypes[0])?;
    let list = lists("b", &[&[1.0, 2.0, 3.0]]);
    let refusal = zip("add", &array, &list)
        .err()
        .map(|error| error.to_string());
    let why = "zip_binary: a row's left and right lists differ in length (2 vs 3)";
    assert_eq!(refusal.as_deref(), Some(why));
    Ok(())
}

#[test]
fn a_zero_width_array_is_refused_at_plan_time_on_either_side() -> Result {
    let zero = array_dtype(DataType::Float64, 0);
    let two = array_dtype(DataType::Float64, 2);
    let why = |side: &str| {
        format!(
            "zip_binary: {side}_column: zero-width Arrays are not supported (polars panics when \
            slicing them); use a List column for zero-length rows, got array[f64, 0]"
        )
    };
    let left = refused::<ZipBinary>(json!({ "op": "add" }), &[zero.clone(), two.clone()])?;
    assert_eq!(left, Some(why("left")));
    let right = refused::<ZipBinary>(json!({ "op": "add" }), &[two, zero])?;
    assert_eq!(right, Some(why("right")));
    Ok(())
}
