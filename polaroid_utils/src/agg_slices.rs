//! The kernel `agg_slices`: per row, a statistic of the values whose paired index is in range.

use polars::prelude::{
    DataType,
    Field,
    Float64Chunked,
    IntoSeries,
    PlSmallStr,
    PolarsResult,
    Series,
    polars_ensure,
};
use serde::Deserialize;

use crate::container::{ensure_equal_widths, require_float_inner};
use crate::kernel::{Kernel, Kind, exactly};
use crate::range::Range;
use crate::rows::{broadcast_len, read, row_at};
use crate::statistic::{Aggregation, Empty};

/// Aggregates per row the values whose paired index is in an included range and no excluded one.
#[derive(Debug, Clone, Deserialize)]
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

    fn field(
        &self,
        fields: &[Field],
    ) -> PolarsResult<Field> {
        let [values, indices] = exactly(fields, Self::NAME)?;
        let (values, inner) = require_float_inner(values.dtype(), "agg_slices: value_column")?;
        let (indices, _) = require_float_inner(indices.dtype(), "agg_slices: index_column")?;
        ensure_equal_widths(
            values,
            indices,
            "agg_slices: value and index Arrays must have equal widths",
        )?;
        Ok(Field::new(
            PlSmallStr::EMPTY,
            self.aggregation
                .dtype(&inner),
        ))
    }

    fn call(
        &self,
        inputs: &[Series],
    ) -> PolarsResult<Series> {
        let [values, indices] = exactly(inputs, Self::NAME)?;
        let (_, inner) = require_float_inner(values.dtype(), "agg_slices: value_column")?;
        require_float_inner(indices.dtype(), "agg_slices: index_column")?;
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
            .cast(
                &self
                    .aggregation
                    .dtype(&inner),
            )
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
