//! The windows and scalings of `apply_fft`, and the one-sided spectrum they shape.

use std::f64::consts::PI;

use polars::prelude::{PolarsResult, polars_err};
use realfft::RealFftPlanner;
use serde::Deserialize;

/// A window applied to the signal before the FFT, in its periodic form; `hann` reads as `hanning`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Window {
    #[default]
    None,
    #[serde(alias = "hann")]
    Hanning,
    Blackman,
}

/// The scaling of a spectrum, in scipy's names, by what a tone of amplitude A reads in its bin.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Scaling {
    #[default]
    None,
    Amplitude,
    AmplitudeSquared,
    Spectrum,
    Density,
}

impl Window {
    /// Returns the window's `len` weights, periodic: its cosines run over `len`, not `len - 1`.
    fn weights(
        self,
        len: usize,
    ) -> Vec<f64> {
        let n = len as f64;
        (0..len)
            .map(|i| {
                let x = 2.0 * PI * i as f64 / n;
                match self {
                    Self::None => 1.0,
                    Self::Hanning => 0.5 * (1.0 - x.cos()),
                    Self::Blackman => 0.42 - 0.5 * x.cos() + 0.08 * (2.0 * x).cos(),
                }
            })
            .collect()
    }
}

/// Returns the one-sided spectrum of `signal`, each bin but DC and Nyquist doubled in its scaling.
pub(super) fn spectrum(
    planner: &mut RealFftPlanner<f64>,
    signal: Vec<f64>,
    window: Window,
    scaling: Scaling,
    sample_rate: f64,
) -> PolarsResult<Vec<f64>> {
    let weights = window.weights(signal.len());
    let mut windowed = signal
        .iter()
        .zip(&weights)
        .map(|(value, weight)| value * weight)
        .collect::<Vec<f64>>();
    let fft = planner.plan_fft_forward(windowed.len());
    let mut bins = fft.make_output_vec();
    fft.process(&mut windowed, &mut bins)
        .map_err(|e| polars_err!(ComputeError: "apply_fft: FFT kernel failed: {e}"))?;
    let s1 = weights
        .iter()
        .sum::<f64>();
    let s2 = weights
        .iter()
        .map(|weight| weight * weight)
        .sum::<f64>();
    let bandwidth = sample_rate * s2 / (s1 * s1);
    let last = bins
        .len()
        .saturating_sub(1);
    Ok(bins
        .iter()
        .enumerate()
        .map(|(i, bin)| {
            let magnitude = bin.norm();
            let side = if i == 0 || i == last { 1.0 } else { 2.0 };
            match scaling {
                Scaling::None => magnitude,
                Scaling::Amplitude => side * magnitude / s1,
                Scaling::AmplitudeSquared => (side * magnitude / s1).powi(2),
                Scaling::Spectrum => side * (magnitude / s1).powi(2),
                Scaling::Density => side * (magnitude / s1).powi(2) / bandwidth,
            }
        })
        .collect())
}
