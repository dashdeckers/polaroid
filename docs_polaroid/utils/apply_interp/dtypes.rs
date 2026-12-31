//! The dtypes of `apply_interp`: the container of `xp`, the inner dtype of `y`, and queries.

use polaroid_plugin::Kernel;
use polaroid_utils::ApplyInterp;
use polars::prelude::*;
use serde_json::json;

use crate::columns::{array_dtype, list_dtype, lists};
use crate::results::{lists_of, values_at};
use crate::{ENGINES, Result, called, collected, expr, kernel, refusal};

#[test]
fn the_output_has_the_container_of_xp_and_the_inner_dtype_of_y() -> Result {
    let float32 = list_dtype(DataType::Float32);
    let floats = list_dtype(DataType::Float64);
    let x = lists("x", &[&[0.0, 1.0, 2.0]]);
    let y = lists("y", &[&[0.0, 10.0, 20.0]]);
    let xp = lists("xp", &[&[0.5, 1.5]]);
    let kernel = kernel::<ApplyInterp>(json!({ "strict": true }))?;
    let narrow = called(
        &kernel,
        &[
            x.clone(),
            y.cast(&float32)?,
            xp.clone(),
        ],
    )?;
    assert_eq!(narrow.dtype(), &float32);
    assert_eq!(values_at(&narrow, 0)?, [5.0, 15.0]);
    let wide = called(
        &kernel,
        &[
            x.cast(&float32)?,
            y.clone(),
            xp.clone(),
        ],
    )?;
    assert_eq!(wide.dtype(), &floats);
    let array = called(
        &kernel,
        &[
            x.clone(),
            y.clone(),
            xp.cast(&array_dtype(DataType::Float64, 2))?,
        ],
    )?;
    assert_eq!(array.dtype(), &array_dtype(DataType::Float64, 2));
    let three = array_dtype(DataType::Float64, 3);
    let listed = called(
        &kernel,
        &[
            x.cast(&three)?,
            y.cast(&three)?,
            xp,
        ],
    )?;
    assert_eq!(listed.dtype(), &floats);
    Ok(())
}

#[test]
fn two_arrays_x_and_y_of_different_widths_are_refused_at_plan_time() -> Result {
    let dtypes = [
        array_dtype(DataType::Float64, 3),
        array_dtype(DataType::Float64, 2),
        list_dtype(DataType::Float64),
    ];
    let why = "apply_interp: x and y Arrays must have equal widths, got 3 and 2";
    let kernel = kernel::<ApplyInterp>(json!({ "strict": true }))?;
    assert_eq!(refusal(kernel.dtype(&dtypes)), Some(why.into()));
    Ok(())
}

#[test]
fn apply_interp_takes_exactly_three_inputs_and_strict_must_be_given() -> Result {
    let kernel = kernel::<ApplyInterp>(json!({ "strict": false }))?;
    let x = lists("x", &[&[0.0, 1.0]]);
    let why = "apply_interp expects exactly 3 inputs, got 2";
    assert_eq!(refusal(called(&kernel, &[x.clone(), x])), Some(why.into()));
    assert!(serde_json::from_value::<ApplyInterp>(json!({})).is_err());
    Ok(())
}

#[test]
fn a_literal_xp_is_read_off_on_every_row_in_both_engines() -> Result {
    let x = lists("x", &[&[0.0, 1.0], &[0.0, 2.0]]);
    let y = lists("y", &[&[0.0, 10.0], &[0.0, 10.0]]);
    let rows = DataFrame::new_infer_height(vec![
        x.into_column(),
        y.into_column(),
    ])?
    .lazy();
    let xp = lit(lists("xp", &[&[0.5, 1.0]])).first();
    let kernel = kernel::<ApplyInterp>(json!({ "strict": true }))?;
    let plan = rows.select([expr(kernel, &[col("x"), col("y"), xp]).alias("read")]);
    for engine in ENGINES {
        let read = lists_of(&plan, engine, "read")?;
        assert_eq!(
            read,
            [
                vec![Some(5.0), Some(10.0)],
                vec![Some(2.5), Some(5.0)]
            ]
        );
        assert_eq!(collected(plan.clone(), engine)?.height(), 2);
    }
    Ok(())
}
