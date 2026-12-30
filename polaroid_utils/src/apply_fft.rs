//! The kernel `apply_fft`: per row, the one-sided spectrum of a signal from DC to Nyquist.

mod spectrum;

use polaroid_plugin::{Kernel, Kind};
use polars::prelude::{DataType, Field, PlSmallStr, PolarsResult, Series, polars_ensure};
use realfft::RealFftPlanner;
use schemars::JsonSchema;
use serde::Deserialize;

use self::spectrum::spectrum;
pub use self::spectrum::{Scaling, Window};
use crate::container::{Container, require_float_inner};
use crate::inputs::exactly;
use crate::transform::transform;

/// The input in the kernel's messages.
const SIGNAL: &str = "apply_fft: signal_column";

/// Takes per row the one-sided FFT of a signal whose length is a power of two of at least 2.
#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ApplyFft {
    /// The rate the signal was sampled at, in Hz; only the scaling `density` uses it.
    pub sample_rate: f64,
    /// The window applied to the signal before the FFT, none if not given.
    pub window: Option<Window>,
    /// The scaling of the spectrum, the plain magnitudes if not given.
    pub scaling: Option<Scaling>,
}

impl Kernel for ApplyFft {
    const NAME: &'static str = "apply_fft";
    const KIND: Kind = Kind::Elementwise;
    const INPUTS: &'static [&'static str] = &["signal_column"];

    fn field(
        &self,
        fields: &[Field],
    ) -> PolarsResult<Field> {
        let [signal] = exactly(fields, Self::NAME)?;
        Ok(Field::new(PlSmallStr::EMPTY, self.checked(signal.dtype())?))
    }

    fn call(
        &self,
        inputs: &[Series],
    ) -> PolarsResult<Series> {
        let [signal] = exactly(inputs, Self::NAME)?;
        polars_ensure!(
            self.sample_rate > 0.0,
            ComputeError: "apply_fft: sample_rate must be positive, got {}",
            self.sample_rate
        );
        let dtype = self.checked(signal.dtype())?;
        let (window, scaling) = (
            self.window
                .unwrap_or_default(),
            self.scaling
                .unwrap_or_default(),
        );
        let mut planner = RealFftPlanner::new();
        transform(Self::NAME, [signal], [false], &dtype, |[signal]| {
            polars_ensure!(
                fits(signal.len()),
                ComputeError:
                "apply_fft: a row's signal has {} samples; the FFT needs a power-of-two \
                length of at least 2 (pre-filter with list.len() to drop such rows)",
                signal.len()
            );
            spectrum(&mut planner, signal, window, scaling, self.sample_rate)
        })
    }
}

impl ApplyFft {
    /// Checks the signal's dtype and returns the output's: an Array of `w` gives one of `w/2 + 1`.
    fn checked(
        &self,
        dtype: &DataType,
    ) -> PolarsResult<DataType> {
        let (container, inner) = require_float_inner(dtype, SIGNAL)?;
        let container = match container {
            Container::List => Container::List,
            Container::Array(width) => {
                polars_ensure!(
                    fits(width),
                    ComputeError:
                    "apply_fft: signal_column has Array width {width}; the FFT needs a \
                    power-of-two length of at least 2"
                );
                Container::Array(width / 2 + 1)
            }
        };
        Ok(container.dtype(inner))
    }
}

/// Returns true if the FFT takes `len` samples: a power of two of at least 2.
fn fits(len: usize) -> bool {
    len >= 2 && len.is_power_of_two()
}
