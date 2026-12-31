//! The kernel `apply_butterworth`: per row, the signal through a zero-phase Butterworth filter.

mod filter;

use butterworth::Cutoff;
use polaroid_plugin::{Kernel, Kind};
use polars::prelude::{DataType, PolarsResult, Series, polars_ensure};
use schemars::JsonSchema;
use serde::Deserialize;

use self::filter::{Design, min_samples};
use crate::container::{Container, require_float_inner};
use crate::inputs::exactly;
use crate::transform::transform;

/// The input in the kernel's messages.
const SIGNAL: &str = "apply_butterworth: signal_column";

/// Filters each row forward and back: a highpass, a lowpass or a bandpass by the cutoffs given.
#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ApplyButterworth {
    /// The rate the signal was sampled at, in Hz.
    pub sample_rate: f64,
    /// The cutoff of a highpass in Hz, or the lower one of a bandpass.
    pub min_freq: Option<f64>,
    /// The cutoff of a lowpass in Hz, or the upper one of a bandpass.
    pub max_freq: Option<f64>,
    /// The order of the filter, 4 if none is given; a bandpass doubles it.
    pub filter_order: Option<usize>,
}

impl Kernel for ApplyButterworth {
    const NAME: &'static str = "apply_butterworth";
    const KIND: Kind = Kind::Elementwise;
    const INPUTS: &'static [&'static str] = &["signal_column"];

    /// Checks the sample rate, the order and an Array's width, and returns the dtype of the output.
    fn dtype(
        &self,
        inputs: &[DataType],
    ) -> PolarsResult<DataType> {
        let [dtype] = exactly(inputs, Self::NAME)?;
        let (container, inner) = require_float_inner(dtype, SIGNAL)?;
        polars_ensure!(
            self.sample_rate > 0.0,
            ComputeError: "apply_butterworth: sample_rate must be positive, got {}",
            self.sample_rate
        );
        let order = self.order();
        polars_ensure!(
            order >= 1,
            ComputeError: "apply_butterworth: filter_order must be at least 1, got {order}"
        );
        if let (Container::Array(width), Some(cutoff)) = (container, self.cutoff()) {
            let needed = min_samples(&cutoff, order);
            polars_ensure!(
                width >= needed,
                ComputeError:
                "apply_butterworth: signal_column has Array width {width} but the order-{order} \
                filter needs at least {needed} samples (reflection padding)"
            );
        }
        Ok(container.dtype(inner))
    }

    fn call(
        &self,
        inputs: &[Series],
        dtype: &DataType,
    ) -> PolarsResult<Series> {
        let [signal] = exactly(inputs, Self::NAME)?;
        let Some(cutoff) = self.cutoff() else {
            return transform(Self::NAME, [signal], [false], dtype, |[signal]| {
                Ok(signal.to_vec())
            });
        };
        let mut design = Design::new(cutoff, self.order(), self.sample_rate)?;
        transform(Self::NAME, [signal], [false], dtype, |[signal]| {
            design.filter(signal)
        })
    }
}

impl ApplyButterworth {
    /// Returns the cutoff `min_freq` and `max_freq` ask for, or None to pass the signal through.
    fn cutoff(&self) -> Option<Cutoff> {
        match (self.min_freq, self.max_freq) {
            (Some(low), Some(high)) => Some(Cutoff::BandPass(low, high)),
            (Some(low), None) => Some(Cutoff::HighPass(low)),
            (None, Some(high)) => Some(Cutoff::LowPass(high)),
            (None, None) => None,
        }
    }

    /// Returns the order of the filter, 4 if none is given.
    fn order(&self) -> usize {
        self.filter_order
            .unwrap_or(4)
    }
}
