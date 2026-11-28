//! The kernel `apply_fft`: the one-sided spectrum of a signal, its windows and its scalings.

mod shapes;

use polaroid_plugin::Kernel;
use polaroid_utils::ApplyFft;
use serde_json::{Value, json};

use crate::columns::lists;
use crate::results::{near, values_at};
use crate::transform::{FS, N, sine};
use crate::{Result, kernel};

/// Returns the bin of a tone of `freq` Hz in the spectrum of `N` samples at `FS`.
fn bin(freq: f64) -> usize {
    (freq * N as f64 / FS).round() as usize
}

/// Returns the spectrum `apply_fft` with `kwargs` makes of `signal`.
fn spectrum(
    kwargs: Value,
    signal: &[f64],
) -> Result<Vec<f64>> {
    let column = kernel::<ApplyFft>(kwargs)?.call(&[lists("s", &[signal])])?;
    values_at(&column, 0)
}

/// Returns the kwargs of `apply_fft` with `window` and `scaling` at `FS`.
fn kwargs(
    window: Value,
    scaling: Value,
) -> Value {
    json!({ "sample_rate": FS, "window": window, "scaling": scaling })
}

#[test]
fn the_amplitude_scaling_reads_a_tones_peak_amplitude_in_its_bin_under_either_window() -> Result {
    for window in ["hann", "blackman"] {
        let got = spectrum(
            kwargs(json!(window), json!("amplitude")),
            &sine(25.0, 3.0, N),
        )?;
        assert_eq!(got.len(), N / 2 + 1);
        assert!(near(got.get(bin(25.0)), 3.0, 1e-9), "{window}");
        assert!(near(got.get(bin(80.0)), 0.0, 1e-9), "{window}");
    }
    Ok(())
}

#[test]
fn hann_is_another_name_for_hanning() -> Result {
    let tone = sine(25.0, 1.0, N);
    let hann = spectrum(kwargs(json!("hann"), json!("amplitude")), &tone)?;
    let hanning = spectrum(kwargs(json!("hanning"), json!("amplitude")), &tone)?;
    assert_eq!(hann, hanning);
    Ok(())
}

#[test]
fn the_spectrum_scaling_reads_a_tones_mean_square() -> Result {
    let got = spectrum(kwargs(json!(null), json!("spectrum")), &sine(25.0, 3.0, N))?;
    assert!(near(got.get(bin(25.0)), 4.5, 1e-9));
    Ok(())
}

#[test]
fn amplitude_squared_is_the_square_of_amplitude_and_spectrum_its_half_but_at_dc() -> Result {
    let signal = sine(25.0, 3.0, N)
        .iter()
        .map(|sample| 2.0 + sample)
        .collect::<Vec<_>>();
    let amplitude = spectrum(kwargs(json!("hann"), json!("amplitude")), &signal)?;
    let squared = spectrum(kwargs(json!("hann"), json!("amplitude_squared")), &signal)?;
    let power = spectrum(kwargs(json!("hann"), json!("spectrum")), &signal)?;
    for (squared, amplitude) in squared
        .iter()
        .zip(&amplitude)
    {
        assert!(near(Some(squared), amplitude * amplitude, 1e-12));
    }
    assert!(near(squared.get(bin(25.0)), 9.0, 1e-9));
    assert!(near(squared.first(), 4.0, 1e-9), "the offset 2, squared");
    assert!(near(power.get(bin(25.0)), 4.5, 1e-9));
    assert!(
        near(power.first(), 4.0, 1e-9),
        "DC is not doubled, so not halved either"
    );
    Ok(())
}

#[test]
fn the_density_integrates_to_the_mean_square_of_the_signal() -> Result {
    let signal = (0..N)
        .map(|i| (i as f64 * 0.37).sin() + (i as f64 * i as f64 * 0.011).cos())
        .collect::<Vec<_>>();
    let density = spectrum(kwargs(json!(null), json!("density")), &signal)?;
    let integral = density
        .iter()
        .sum::<f64>()
        * FS
        / N as f64;
    let mean_square = signal
        .iter()
        .map(|sample| sample * sample)
        .sum::<f64>()
        / N as f64;
    assert!(near(Some(&integral), mean_square, 1e-9));
    Ok(())
}

#[test]
fn the_density_is_the_spectrum_over_the_noise_bandwidth_of_the_window() -> Result {
    let tone = sine(25.0, 1.0, N);
    let power = spectrum(kwargs(json!("hann"), json!("spectrum")), &tone)?;
    let density = spectrum(kwargs(json!("hann"), json!("density")), &tone)?;
    let bandwidth = 1.5 * FS / N as f64;
    for (density, power) in density
        .iter()
        .zip(&power)
    {
        assert!(near(Some(density), power / bandwidth, 1e-12));
    }
    Ok(())
}

#[test]
fn a_window_or_scaling_the_kernel_does_not_know_is_refused() {
    assert!(kernel::<ApplyFft>(kwargs(json!("hamming"), json!(null))).is_err());
    assert!(kernel::<ApplyFft>(kwargs(json!(null), json!("power"))).is_err());
    assert!(kernel::<ApplyFft>(kwargs(json!(null), json!("psd"))).is_err());
    assert!(kernel::<ApplyFft>(json!({ "sample_rate": FS })).is_ok());
}
