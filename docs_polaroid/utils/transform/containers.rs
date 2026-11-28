//! The dtypes of the transforms: Arrays, Float32 rounded once, zero widths and dtypes refused.

use polaroid_plugin::Kernel;
use polaroid_utils::{ApplyButterworth, ApplyFft, ApplyInterp};
use polars::prelude::*;
use serde_json::json;

use super::FS;
use crate::columns::{array_dtype, list_dtype, lists};
use crate::results::values_at;
use crate::{Result, kernel, refused};

/// Checks that `kernel` returns for `inputs` as Float32 its result in Float64, rounded once.
fn rounds_once<K: Kernel>(
    kernel: K,
    inputs: &[Series],
) -> Result {
    let float32 = list_dtype(DataType::Float32);
    let narrow = inputs
        .iter()
        .map(|input| input.cast(&float32))
        .collect::<PolarsResult<Vec<_>>>()?;
    let widened = narrow
        .iter()
        .map(|input| input.cast(&list_dtype(DataType::Float64)))
        .collect::<PolarsResult<Vec<_>>>()?;
    let fields = narrow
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
    assert_eq!(
        kernel
            .field(&fields)?
            .dtype,
        float32
    );
    let got = kernel.call(&narrow)?;
    assert_eq!(got.dtype(), &float32);
    let rounded = kernel
        .call(&widened)?
        .cast(&float32)?;
    assert!(got.equals_missing(&rounded), "{got:?} against {rounded:?}");
    Ok(())
}

#[test]
fn a_float32_input_gives_float32_computed_in_f64_and_rounded_once() -> Result {
    let signal = (0..32)
        .map(|i| f64::from(i % 5) + 0.1)
        .collect::<Vec<_>>();
    let x = (0..32)
        .map(|i| f64::from(i) * 0.3)
        .collect::<Vec<_>>();
    let signal = lists("s", &[&signal]);
    rounds_once(
        kernel::<ApplyFft>(json!({ "sample_rate": FS }))?,
        std::slice::from_ref(&signal),
    )?;
    let lowpass = json!({ "sample_rate": FS, "max_freq": 50.0 });
    rounds_once(
        kernel::<ApplyButterworth>(lowpass)?,
        std::slice::from_ref(&signal),
    )?;
    let inputs = [
        lists("x", &[&x]),
        signal,
        lists("xp", &[&[0.1, 2.35, 7.7]]),
    ];
    rounds_once(kernel::<ApplyInterp>(json!({ "strict": true }))?, &inputs)
}

#[test]
fn an_array_gives_what_the_same_list_gives_in_an_array_as_wide_as_the_output() -> Result {
    let signal = (0..32)
        .map(|i| f64::from(i % 5))
        .collect::<Vec<_>>();
    let list = lists("s", &[&signal]);
    let array = list.cast(&array_dtype(DataType::Float64, 32))?;
    let amplitude = json!({ "sample_rate": FS, "window": "hanning", "scaling": "amplitude" });
    let fft = kernel::<ApplyFft>(amplitude)?;
    let spectrum = fft.call(std::slice::from_ref(&array))?;
    assert_eq!(spectrum.dtype(), &array_dtype(DataType::Float64, 17));
    assert_eq!(
        values_at(&spectrum, 0)?,
        values_at(&fft.call(std::slice::from_ref(&list))?, 0)?
    );
    let lowpass = kernel::<ApplyButterworth>(json!({ "sample_rate": FS, "max_freq": 50.0 }))?;
    let filtered = lowpass.call(std::slice::from_ref(&array))?;
    assert_eq!(filtered.dtype(), array.dtype());
    assert_eq!(
        values_at(&filtered, 0)?,
        values_at(&lowpass.call(&[list])?, 0)?
    );
    Ok(())
}

#[test]
fn a_zero_width_array_is_refused_at_plan_time_in_every_input_at_any_depth() -> Result {
    let zero = array_dtype(DataType::Float64, 0);
    let two = array_dtype(DataType::Float64, 2);
    let fft = json!({ "sample_rate": FS });
    let lowpass = json!({ "sample_rate": FS, "max_freq": 50.0 });
    let strict = json!({ "strict": true });
    let refusals = [
        refused::<ApplyFft>(fft.clone(), std::slice::from_ref(&zero))?,
        refused::<ApplyFft>(fft.clone(), &[array_dtype(zero.clone(), 2)])?,
        refused::<ApplyFft>(fft, &[list_dtype(zero.clone())])?,
        refused::<ApplyButterworth>(lowpass, std::slice::from_ref(&zero))?,
        refused::<ApplyInterp>(
            strict.clone(),
            &[
                zero.clone(),
                two.clone(),
                two.clone(),
            ],
        )?,
        refused::<ApplyInterp>(
            strict.clone(),
            &[
                two.clone(),
                zero.clone(),
                two.clone(),
            ],
        )?,
        refused::<ApplyInterp>(strict, &[two.clone(), two, zero])?,
    ];
    for why in refusals {
        let why = why.unwrap_or_default();
        assert!(why.contains("zero-width Arrays are not supported"), "{why}");
    }
    Ok(())
}

#[test]
fn an_inner_dtype_that_is_not_a_float_is_refused_at_plan_time_naming_the_input() -> Result {
    let ints = list_dtype(DataType::Int64);
    let floats = list_dtype(DataType::Float64);
    let why = |label: &str| {
        Some(format!(
            "{label} must have a Float32 or Float64 inner dtype, got list[i64]"
        ))
    };
    let fft = json!({ "sample_rate": FS });
    assert_eq!(
        refused::<ApplyFft>(fft, std::slice::from_ref(&ints))?,
        why("apply_fft: signal_column")
    );
    let lowpass = json!({ "sample_rate": FS, "max_freq": 50.0 });
    assert_eq!(
        refused::<ApplyButterworth>(lowpass, std::slice::from_ref(&ints))?,
        why("apply_butterworth: signal_column")
    );
    let inputs = [
        [
            ints.clone(),
            floats.clone(),
            floats.clone(),
        ],
        [
            floats.clone(),
            ints.clone(),
            floats.clone(),
        ],
        [floats.clone(), floats, ints],
    ];
    for (inputs, name) in inputs.iter().zip([
        "x_column",
        "y_column",
        "xp_column",
    ]) {
        let why = why(&format!("apply_interp: {name}"));
        assert_eq!(
            refused::<ApplyInterp>(json!({ "strict": true }), inputs)?,
            why
        );
    }
    Ok(())
}
