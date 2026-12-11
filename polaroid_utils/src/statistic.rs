//! The statistics of a selection of values, and the aggregations that name them.

use std::cmp::Ordering;

use polars::prelude::DataType;
use schemars::JsonSchema;
use serde::Deserialize;

/// A statistic a kernel computes over a selection of values, named in lower case.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum Aggregation {
    Sum,
    Mean,
    Median,
    Min,
    Max,
    Std,
    Delta,
    Count,
}

/// The sum of a selection of none: null, or zero as Polars has it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum Empty {
    Null,
    Zero,
}

impl Aggregation {
    /// Returns the result, null for a selection of none, but `count` is 0, `sum` follows `empty`.
    pub fn apply(
        self,
        values: &[f64],
        empty: Empty,
    ) -> Option<f64> {
        match self {
            Self::Sum if values.is_empty() && empty == Empty::Zero => Some(0.0),
            Self::Sum => sum(values),
            Self::Mean => mean(values),
            Self::Median => median(values),
            Self::Min => min(values),
            Self::Max => max(values),
            Self::Std => std(values),
            Self::Delta => Some(max(values)? - min(values)?),
            Self::Count => Some(values.len() as f64),
        }
    }

    /// Returns the dtype of the result: the values' own float dtype, or UInt32 for `count`.
    pub(crate) fn dtype(
        self,
        inner: &DataType,
    ) -> DataType {
        match self {
            Self::Count => DataType::UInt32,
            _ => inner.clone(),
        }
    }
}

/// Adds the values in order from +0.0, so a lone -0.0 sums to +0.0.
fn sum(values: &[f64]) -> Option<f64> {
    (!values.is_empty()).then(|| {
        values
            .iter()
            .fold(0.0, |total, value| total + value)
    })
}

/// Returns the sum divided by the count, so that NaN poisons it as it poisons the sum.
fn mean(values: &[f64]) -> Option<f64> {
    Some(sum(values)? / values.len() as f64)
}

/// Returns the sample standard deviation (ddof 1) in two passes, null below two values.
pub(crate) fn std(values: &[f64]) -> Option<f64> {
    if values.len() < 2 {
        return None;
    }
    let mean = mean(values)?;
    let squares = values
        .iter()
        .map(|value| (value - mean).powi(2))
        .sum::<f64>();
    Some((squares / (values.len() - 1) as f64).sqrt())
}

/// Returns the median after a stable sort with NaN last, so of equal values the first comes first.
fn median(values: &[f64]) -> Option<f64> {
    let mut sorted = values.to_vec();
    sorted.sort_by(|a, b| tot_cmp(*a, *b));
    middle(&sorted)
}

/// Returns the middle of sorted values, or the midpoint of the two middle ones when even.
pub(crate) fn middle(sorted: &[f64]) -> Option<f64> {
    let half = sorted.len() / 2;
    if sorted
        .len()
        .is_multiple_of(2)
    {
        Some(midpoint(
            *sorted.get(half.checked_sub(1)?)?,
            *sorted.get(half)?,
        ))
    } else {
        sorted
            .get(half)
            .copied()
    }
}

/// Returns the point halfway from `a` to `b` as Polars' median has it, so two values further
/// apart than the largest float give infinity; equal values return `a` itself.
fn midpoint(
    a: f64,
    b: f64,
) -> f64 {
    if a == b { a } else { a + (b - a) * 0.5 }
}

/// Returns the smallest value, skipping NaN unless all are NaN.
fn min(values: &[f64]) -> Option<f64> {
    (!values.is_empty()).then(|| {
        values
            .iter()
            .fold(f64::NAN, |least, &value| min_fold(least, value))
    })
}

/// Returns the largest value, skipping NaN unless all are NaN.
fn max(values: &[f64]) -> Option<f64> {
    (!values.is_empty()).then(|| {
        values
            .iter()
            .fold(f64::NAN, |most, &value| max_fold(most, value))
    })
}

/// Returns the smaller of a running minimum and `x`; NaN is skipped, and a tie keeps the first.
pub(crate) fn min_fold(
    least: f64,
    x: f64,
) -> f64 {
    if least.is_nan() || (!x.is_nan() && x < least) {
        x
    } else {
        least
    }
}

/// Returns the larger of a running maximum and `x`; NaN is skipped, and a tie keeps the first.
pub(crate) fn max_fold(
    most: f64,
    x: f64,
) -> f64 {
    if most.is_nan() || (!x.is_nan() && x > most) {
        x
    } else {
        most
    }
}

/// Compares two floats as Polars sorts them: NaN equals NaN and is above all, and -0.0 equals 0.0.
pub(crate) fn tot_cmp(
    a: f64,
    b: f64,
) -> Ordering {
    a.partial_cmp(&b)
        .unwrap_or_else(|| {
            a.is_nan()
                .cmp(&b.is_nan())
        })
}
