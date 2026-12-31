//! The rule of the transforms: a null value nulls its row, an empty list is refused, NaN flows on.

mod containers;
mod queries;

use std::f64::consts::PI;

use polaroid_utils::{ApplyButterworth, ApplyFft, ApplyInterp};
use serde_json::json;

use crate::columns::{lists, nullable};
use crate::results::values_at;
use crate::{Result, called, kernel, refusal};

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
        called(&kernel::<ApplyFft>(json!({ "sample_rate": FS }))?, &signals)?,
        called(&kernel::<ApplyButterworth>(lowpass)?, &signals)?,
        called(
            &kernel::<ApplyButterworth>(json!({ "sample_rate": FS }))?,
            &signals,
        )?,
        called(
            &interp,
            &[
                rows.clone(),
                fine.clone(),
                fine.clone(),
            ],
        )?,
        called(
            &interp,
            &[
                fine.clone(),
                rows.clone(),
                fine.clone(),
            ],
        )?,
        called(&interp, &[fine.clone(), fine, rows])?,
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
    assert_eq!(refusal(called(&fft, &empty)), why("apply_fft"));
    let lowpass = kernel::<ApplyButterworth>(json!({ "sample_rate": FS, "max_freq": 50.0 }))?;
    assert_eq!(refusal(called(&lowpass, &empty)), why("apply_butterworth"));
    let through = kernel::<ApplyButterworth>(json!({ "sample_rate": FS }))?;
    assert_eq!(refusal(called(&through, &empty)), why("apply_butterworth"));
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
    let spectrum = values_at(&called(&amplitude, &[nan])?, 0)?;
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
    let spectrum = values_at(&called(&amplitude, &[infinite])?, 0)?;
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
    let filtered = values_at(&called(&lowpass, &[nan])?, 0)?;
    assert!(
        filtered
            .iter()
            .any(|sample| sample.is_nan())
    );
    Ok(())
}
