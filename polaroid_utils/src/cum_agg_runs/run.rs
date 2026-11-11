//! A run of `cum_agg_runs`: the statistic so far of the values under consecutive true gates.

use std::cmp::Ordering;

use crate::statistic::{Aggregation, max_fold, middle, min_fold, std, tot_cmp};

/// A run's count, sum, least and greatest value so far, and its values for `std` or `median`.
pub(super) struct Run {
    /// The statistic the run returns.
    aggregation: Aggregation,
    /// The number of values so far.
    count: usize,
    /// The values so far added in order from +0.0, as Polars' `cum_sum` adds them.
    sum: f64,
    /// The smallest value so far; NaN is skipped, and a tie keeps the first.
    min: f64,
    /// The largest value so far; NaN is skipped, and a tie keeps the first.
    max: f64,
    /// The values so far in order, kept for `std` only.
    values: Vec<f64>,
    /// The values so far sorted stably with NaN last, kept for `median` only.
    sorted: Vec<f64>,
}

impl Run {
    /// Returns a run of no values.
    pub(super) fn new(aggregation: Aggregation) -> Self {
        Self {
            aggregation,
            count: 0,
            sum: 0.0,
            min: f64::NAN,
            max: f64::NAN,
            values: Vec::new(),
            sorted: Vec::new(),
        }
    }

    /// Adds `value` and returns the statistic; a null adds nothing and is null but for `count`.
    pub(super) fn next(
        &mut self,
        value: Option<f64>,
    ) -> Option<f64> {
        let Some(value) = value else {
            return (self.aggregation == Aggregation::Count).then_some(self.count as f64);
        };
        self.push(value);
        self.statistic()
    }

    /// Adds `value` to the run.
    fn push(
        &mut self,
        value: f64,
    ) {
        self.count += 1;
        self.sum += value;
        self.min = min_fold(self.min, value);
        self.max = max_fold(self.max, value);
        match self.aggregation {
            Aggregation::Std => self
                .values
                .push(value),
            Aggregation::Median => {
                let after = self
                    .sorted
                    .partition_point(|&sorted| tot_cmp(sorted, value) != Ordering::Greater);
                self.sorted
                    .insert(after, value);
            }
            _ => {}
        }
    }

    /// Returns the statistic of the values so far.
    fn statistic(&self) -> Option<f64> {
        match self.aggregation {
            Aggregation::Sum => Some(self.sum),
            Aggregation::Mean => Some(self.sum / self.count as f64),
            Aggregation::Median => middle(&self.sorted),
            Aggregation::Min => Some(self.min),
            Aggregation::Max => Some(self.max),
            Aggregation::Std => std(&self.values),
            Aggregation::Delta => Some(self.max - self.min),
            Aggregation::Count => Some(self.count as f64),
        }
    }
}
