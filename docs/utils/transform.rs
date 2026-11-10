//! The rule of the transforms: a null value nulls its row, an empty list is refused, NaN flows on.

mod containers;

use std::f64::consts::PI;

use polaroid_utils::{ApplyButterworth, ApplyFft, ApplyInterp, Kernel};
use polars::prelude::*;
use serde_json::json;

use crate::{Result, kernel, list_dtype, lists, nullable, refusal, values_at};

/// The rate the test signals are sampled at, in Hz.
pub(crate) const FS: f64 = 200.0;

/// The number of samples of a test signal, a power of two.
pub(crate) const N: usize = 512;

/// Returns `n` samples of a sine of `freq` Hz and `amplitude`, sampled at `FS`.
pub(crate) fn sine(
    freq: f64,
    amplitude: f64,
    n: usize,
) -> Vec<f64> {
    (0..n)
        .map(|i| amplitude * (2.0 * PI * freq * i as f64 / FS).sin())
        .collect()
}

/// Returns `signal` with sample 100 replaced by `value`.
fn spoiled(
    signal: Vec<f64>,
    value: f64,
) -> Vec<f64> {
    signal
        .into_iter()
        .enumerate()
        .map(|(i, sample)| if i == 100 { value } else { sample })
        .collect()
}

/// Checks that `kernel` returns for `signal` as Float32 its result in Float64, rounded once.
fn rounds_once<K: Kernel>(
    kernel: K,
    signal: &Series,
) -> Result {
    let float32 = list_dtype(DataType::Float32);
    let narrow = signal.cast(&float32)?;
    let field = Field::new(
        "s".into(),
        narrow
            .dtype()
            .clone(),
    );
    assert_eq!(
        kernel
            .field(&[field])?
            .dtype,
        float32
    );
    let widened = narrow.cast(&list_dtype(DataType::Float64))?;
    let got = kernel.call(&[narrow])?;
    let rounded = kernel
        .call(&[widened])?
        .cast(&float32)?;
    assert!(got.equals_missing(&rounded), "{got:?} against {rounded:?}");
    Ok(())
}

#[test]
fn a_null_row_or_a_null_value_makes_a_null_row_in_every_transform_and_every_input() -> Result {
    let good = (0..16)
        .map(|i| Some(f64::from(i)))
        .collect::<Vec<_>>();
    let bad = (0..16)
        .map(|i| (i != 1).then_some(f64::from(i)))
        .collect::<Vec<_>>();
    let rows = nullable("s", &[Some(&good), Some(&bad), None]);
    let fine = nullable("s", &[Some(&good[..]); 3]);
    let signals = [rows.clone()];
    let lowpass = json!({ "sample_rate": FS, "max_freq": 20.0 });
    let interp = kernel::<ApplyInterp>(json!({ "strict": true }))?;
    let outputs = [
        kernel::<ApplyFft>(json!({ "sample_rate": FS }))?.call(&signals)?,
        kernel::<ApplyButterworth>(lowpass)?.call(&signals)?,
        kernel::<ApplyButterworth>(json!({ "sample_rate": FS }))?.call(&signals)?,
        interp.call(&[
            rows.clone(),
            fine.clone(),
            fine.clone(),
        ])?,
        interp.call(&[
            fine.clone(),
            rows.clone(),
            fine.clone(),
        ])?,
        interp.call(&[fine.clone(), fine, rows])?,
    ];
    let nulls = [
        Some(false),
        Some(true),
        Some(true),
    ];
    for output in outputs {
        assert_eq!(
            output
                .is_null()
                .iter()
                .collect::<Vec<_>>(),
            nulls
        );
    }
    Ok(())
}

#[test]
fn an_empty_list_is_refused_with_the_name_of_the_transform() -> Result {
    let empty = [lists("s", &[&[]])];
    let why = |name: &str| {
        Some(format!(
            "{name}: a row's list is empty; a transform needs at least one sample \
            (pre-filter with list.len() to drop such rows)"
        ))
    };
    let fft = kernel::<ApplyFft>(json!({ "sample_rate": FS }))?;
    assert_eq!(refusal(fft.call(&empty)), why("apply_fft"));
    let lowpass = kernel::<ApplyButterworth>(json!({ "sample_rate": FS, "max_freq": 50.0 }))?;
    assert_eq!(refusal(lowpass.call(&empty)), why("apply_butterworth"));
    let through = kernel::<ApplyButterworth>(json!({ "sample_rate": FS }))?;
    assert_eq!(refusal(through.call(&empty)), why("apply_butterworth"));
    Ok(())
}

#[test]
fn nan_and_infinity_flow_through_a_transform_into_its_output_and_never_null_it() -> Result {
    let amplitude = kernel::<ApplyFft>(json!({ "sample_rate": FS, "scaling": "amplitude" }))?;
    let nan = lists(
        "s",
        &[&spoiled(
            sine(25.0, 1.0, N),
            f64::NAN,
        )],
    );
    let spectrum = values_at(&amplitude.call(&[nan])?, 0)?;
    assert!(
        spectrum
            .iter()
            .all(|bin| bin.is_nan())
    );
    let infinite = lists(
        "s",
        &[&spoiled(
            sine(25.0, 1.0, N),
            f64::INFINITY,
        )],
    );
    let spectrum = values_at(&amplitude.call(&[infinite])?, 0)?;
    assert!(
        spectrum
            .iter()
            .all(|bin| !bin.is_finite())
    );
    assert!(
        spectrum
            .iter()
            .any(|bin| bin.is_infinite())
    );
    let lowpass = kernel::<ApplyButterworth>(json!({ "sample_rate": FS, "max_freq": 20.0 }))?;
    let nan = lists(
        "s",
        &[&spoiled(
            sine(5.0, 1.0, N),
            f64::NAN,
        )],
    );
    let filtered = values_at(&lowpass.call(&[nan])?, 0)?;
    assert!(
        filtered
            .iter()
            .any(|sample| sample.is_nan())
    );
    Ok(())
}

#[test]
fn a_float32_signal_gives_float32_computed_in_f64_and_rounded_once() -> Result {
    let signal = (0..32)
        .map(|i| f64::from(i % 5) + 0.1)
        .collect::<Vec<_>>();
    let signal = lists("s", &[&signal]);
    rounds_once(kernel::<ApplyFft>(json!({ "sample_rate": FS }))?, &signal)?;
    let lowpass = json!({ "sample_rate": FS, "max_freq": 50.0 });
    rounds_once(kernel::<ApplyButterworth>(lowpass)?, &signal)
}
