//! The kernel `agg_lists`: one list per group, each position a statistic of that position's values.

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

use crate::column;
use crate::container::{Container, require_float_inner};
use crate::kernel::{Kernel, Kind, exactly};
use crate::rows::Rows;
use crate::statistic::{Aggregation, Empty};

/// The name of the input in the kernel's messages.
const LABEL: &str = "agg_lists: list_column";

/// Aggregates a list column position by position over the rows of a group, into one list.
#[derive(Debug, Clone, Deserialize)]
pub struct AggLists {
    /// The length of the result: a longer row is cut, and a shorter one adds nothing past its end.
    pub list_length: usize,
    /// The statistic of each position's values.
    pub aggregation: Aggregation,
    /// The sum of a position with no values.
    pub empty: Empty,
    /// If true, a row with values past `list_length` is refused instead of cut.
    pub strict: bool,
}

impl Kernel for AggLists {
    const NAME: &'static str = "agg_lists";
    const KIND: Kind = Kind::ReturnsScalar;

    fn field(
        &self,
        fields: &[Field],
    ) -> PolarsResult<Field> {
        let [column] = exactly(fields, Self::NAME)?;
        let (container, inner) = self.split(column.dtype())?;
        Ok(Field::new(
            PlSmallStr::EMPTY,
            container.dtype(
                self.aggregation
                    .dtype(&inner),
            ),
        ))
    }

    fn call(
        &self,
        inputs: &[Series],
    ) -> PolarsResult<Series> {
        let [column] = exactly(inputs, Self::NAME)?;
        let (container, inner) = self.split(column.dtype())?;
        let rows = Rows::floats(column, LABEL)?;
        let mut positions = vec![Vec::new(); self.list_length];
        for row in (0..rows.len()).filter_map(|i| rows.row(i)) {
            self.ensure_fits(row)?;
            for (position, value) in positions
                .iter_mut()
                .zip(row)
            {
                position.extend(*value);
            }
        }
        let values = positions
            .iter()
            .map(|values| {
                self.aggregation
                    .apply(values, self.empty)
            })
            .collect::<Float64Chunked>();
        let dtype = self
            .aggregation
            .dtype(&inner);
        column::floats(values, &dtype)?
            .implode()?
            .into_series()
            .cast(&container.dtype(dtype))
    }
}

impl AggLists {
    /// Splits the input's dtype, refusing a `list_length` of 0 and an Array of another width.
    fn split(
        &self,
        dtype: &DataType,
    ) -> PolarsResult<(Container, DataType)> {
        polars_ensure!(
            self.list_length >= 1,
            ComputeError: "agg_lists: list_length must be at least 1, got {}", self.list_length
        );
        let (container, inner) = require_float_inner(dtype, LABEL)?;
        if let Container::Array(width) = container {
            polars_ensure!(
                width == self.list_length,
                ComputeError:
                "agg_lists: list_length={} does not match the Array width {width}",
                self.list_length
            );
        }
        Ok((container, inner))
    }

    /// Refuses under `strict` a row with a value past `list_length`; a tail of nulls loses nothing.
    fn ensure_fits(
        &self,
        row: &[Option<f64>],
    ) -> PolarsResult<()> {
        let past = row
            .iter()
            .skip(self.list_length)
            .any(Option::is_some);
        polars_ensure!(
            !(self.strict && past),
            ComputeError:
            "agg_lists: a row has list length {} with non-null values past \
            list_length={} (strict=true)",
            row.len(), self.list_length
        );
        Ok(())
    }
}
