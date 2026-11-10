//! The filter of `apply_butterworth`: its cutoffs checked, the samples a row needs, its design.

use butterworth::{Cutoff, Filter};
use polars::prelude::{PolarsResult, polars_ensure, polars_err};

/// A Butterworth filter's design of checked cutoffs, made when the first row long enough comes.
pub(super) struct Design {
    cutoff: Cutoff,
    order: usize,
    sample_rate: f64,
    needed: usize,
    filter: Option<Filter>,
}

impl Design {
    /// Returns the design, refusing a cutoff outside (0, sample_rate/2) or a band that is empty.
    pub(super) fn new(
        cutoff: Cutoff,
        order: usize,
        sample_rate: f64,
    ) -> PolarsResult<Self> {
        let nyquist = sample_rate / 2.0;
        let within = |name: &str, freq: f64| {
            polars_ensure!(
                freq > 0.0 && freq < nyquist,
                ComputeError:
                "apply_butterworth: {name} must be in (0, sample_rate/2 = {nyquist}), \
                got {freq}"
            );
            Ok(())
        };
        match cutoff {
            Cutoff::HighPass(freq) => within("min_freq", freq)?,
            Cutoff::LowPass(freq) => within("max_freq", freq)?,
            Cutoff::BandPass(low, high) | Cutoff::BandStop(low, high) => {
                within("min_freq", low)?;
                within("max_freq", high)?;
                polars_ensure!(
                    low < high,
                    ComputeError:
                    "apply_butterworth: bandpass requires min_freq < max_freq, \
                    got {low} >= {high}"
                );
            }
        }
        Ok(Self {
            needed: min_samples(&cutoff, order),
            cutoff,
            order,
            sample_rate,
            filter: None,
        })
    }

    /// Returns `signal` filtered forward and back, refusing a row no longer than the padding.
    pub(super) fn filter(
        &mut self,
        signal: &[f64],
    ) -> PolarsResult<Vec<f64>> {
        let (order, needed) = (self.order, self.needed);
        polars_ensure!(
            signal.len() >= needed,
            ComputeError:
            "apply_butterworth: a row's signal has {} samples but the order-{order} \
            filter needs at least {needed} (reflection padding; pre-filter \
            with list.len() to drop such rows)",
            signal.len()
        );
        let filter = match &mut self.filter {
            Some(filter) => filter,
            none => none.insert(
                Filter::new(order, self.sample_rate, self.cutoff.clone()).map_err(|e| {
                    polars_err!(ComputeError: "apply_butterworth: failed to create filter: {e:?}")
                })?,
            ),
        };
        filter
            .bidirectional(&signal.to_vec())
            .map_err(|e| polars_err!(ComputeError: "apply_butterworth: filter failed: {e:?}"))
    }
}

/// Returns the samples a row needs: one more than the padding, 3 times the order, twice for a band.
pub(super) fn min_samples(
    cutoff: &Cutoff,
    order: usize,
) -> usize {
    let order = match cutoff {
        Cutoff::BandPass(..) | Cutoff::BandStop(..) => order.saturating_mul(2),
        Cutoff::HighPass(_) | Cutoff::LowPass(_) => order,
    };
    order
        .saturating_mul(3)
        .saturating_add(1)
}
