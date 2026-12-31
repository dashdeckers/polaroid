//! The kernel `agg_slices`: per row, a statistic of the values whose paired index is in range.

use polaroid_plugin::{Kernel, Kind};
use polars::prelude::{DataType, Float64Chunked, IntoSeries, PolarsResult, Series, polars_ensure};
use schemars::JsonSchema;
use serde::Deserialize;

use crate::container::{ensure_equal_widths, require_float_inner};
use crate::inputs::exactly;
use crate::range::Range;
use crate::rows::{broadcast_len, read, row_at};
use crate::statistic::{Aggregation, Empty};

/// The input `value` in the kernel's messages.
const VALUE: &str = "agg_slices: value_column";

/// The input `index` in the kernel's messages.
const INDEX: &str = "agg_slices: index_column";

/// Aggregates per row the values whose paired index is in an included range and no excluded one.
#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct AggSlices {
    /// The statistic of the selected values.
    pub aggregation: Aggregation,
    /// The ranges an index must be in; none given takes every index that is not NaN.
    pub slices_include: Option<Vec<Range>>,
    /// The ranges an index must not be in.
    pub slices_exclude: Option<Vec<Range>>,
    /// The sum of a selection of none.
    pub empty: Empty,
}

impl Kernel for AggSlices {
    const NAME: &'static str = "agg_slices";
    const KIND: Kind = Kind::Elementwise;
    const INPUTS: &'static [&'static str] = &["value_column", "index_column"];

    /// Checks the dtypes and returns the output's: the values' float dtype, UInt32 for `count`.
    fn dtype(
        &self,
        inputs: &[DataType],
    ) -> PolarsResult<DataType> {
        let [values, indices] = exactly(inputs, Self::NAME)?;
        let (values, inner) = require_float_inner(values, VALUE)?;
        let (indices, _) = require_float_inner(indices, INDEX)?;
        ensure_equal_widths(
            values,
            indices,
            "agg_slices: value and index Arrays must have equal widths",
        )?;
        Ok(self
            .aggregation
            .dtype(&inner))
    }

    fn call(
        &self,
        inputs: &[Series],
        dtype: &DataType,
    ) -> PolarsResult<Series> {
        let [values, indices] = exactly(inputs, Self::NAME)?;
        let (values, indices) = (
            read(values, &DataType::Float64)?,
            read(indices, &DataType::Float64)?,
        );
        let len = broadcast_len(&[values.len(), indices.len()], Self::NAME)?;
        let out = (0..len)
            .map(|i| match (row_at(&values, i), row_at(&indices, i)) {
                (Some(values), Some(indices)) => self.aggregate(values.f64()?, indices.f64()?),
                _ => Ok(None),
            })
            .collect::<PolarsResult<Float64Chunked>>()?;
        out.into_series()
            .cast(dtype)
    }
}

impl AggSlices {
    /// Returns the statistic of one row's selected values; a null value or index drops its pair.
    fn aggregate(
        &self,
        values: &Float64Chunked,
        indices: &Float64Chunked,
    ) -> PolarsResult<Option<f64>> {
        polars_ensure!(
            values.len() == indices.len(),
            ComputeError: "agg_slices: value and index lists differ in length ({} vs {})",
            values.len(), indices.len()
        );
        let selected = values
            .iter()
            .zip(indices.iter())
            .filter_map(|(value, index)| Some((value?, index?)))
            .filter(|&(_, index)| self.selects(index))
            .map(|(value, _)| value)
            .collect::<Vec<f64>>();
        Ok(self
            .aggregation
            .apply(&selected, self.empty))
    }

    /// Returns true if `index` is in an included range and in no excluded one.
    fn selects(
        &self,
        index: f64,
    ) -> bool {
        let included = self
            .slices_include
            .as_deref()
            .map_or(!index.is_nan(), |ranges| {
                ranges
                    .iter()
                    .any(|range| range.contains(index))
            });
        let excluded = self
            .slices_exclude
            .iter()
            .flatten()
            .any(|range| range.contains(index));
        included && !excluded
    }
}
