//! The kernel `agg_lists`: one list per group, each position a statistic of that position's values.

use polaroid_plugin::{Kernel, Kind};
use polars::prelude::{
    DataType,
    Field,
    Float64Chunked,
    IntoSeries,
    PlSmallStr,
    PolarsResult,
    Series,
    polars_ensure,
    polars_err,
};
use schemars::JsonSchema;
use serde::Deserialize;

use crate::container::{Container, as_list, require_float_inner};
use crate::inputs::exactly;
use crate::statistic::{Aggregation, Empty};

/// The name of the input in the kernel's messages.
const LABEL: &str = "agg_lists: list_column";

/// The refusal of a `list_length` whose list the memory cannot take.
const TOO_LONG: &str = "agg_lists: there is no memory for a list of list_length values";

/// Aggregates a list column position by position over the rows of a group, into one list.
#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct AggLists {
    /// The length of the result: a longer row is cut, and a shorter one adds nothing past its end.
    pub list_length: usize,
    /// The statistic of each position's values.
    pub aggregation: Aggregation,
    /// The sum of a selection of none.
    pub empty: Empty,
    /// If true, a row with values past `list_length` is refused instead of cut.
    pub strict: bool,
}

impl Kernel for AggLists {
    const NAME: &'static str = "agg_lists";
    const KIND: Kind = Kind::ReturnsScalar;
    const INPUTS: &'static [&'static str] = &["list_column"];

    fn field(
        &self,
        fields: &[Field],
    ) -> PolarsResult<Field> {
        let [column] = exactly(fields, Self::NAME)?;
        Ok(Field::new(PlSmallStr::EMPTY, self.checked(column.dtype())?))
    }

    fn call(
        &self,
        inputs: &[Series],
    ) -> PolarsResult<Series> {
        let [column] = exactly(inputs, Self::NAME)?;
        let dtype = self.checked(column.dtype())?;
        let lists = as_list(column)?.cast(&DataType::List(Box::new(DataType::Float64)))?;
        let mut positions: Vec<Vec<f64>> = Vec::new();
        for row in lists
            .list()?
            .amortized_iter()
            .flatten()
        {
            let row = row.as_ref().f64()?;
            self.ensure_fits(row)?;
            let reach = row
                .len()
                .min(self.list_length);
            if positions.len() < reach {
                positions.resize_with(reach, Vec::new);
            }
            for (position, value) in positions
                .iter_mut()
                .zip(row.iter())
            {
                position.extend(value);
            }
        }
        let mut values = Vec::new();
        values
            .try_reserve_exact(self.list_length)
            .map_err(|_| polars_err!(ComputeError: "{TOO_LONG}, got {}", self.list_length))?;
        values.extend((0..self.list_length).map(|at| {
            let values = positions
                .get(at)
                .map_or(&[][..], Vec::as_slice);
            self.aggregation
                .apply(values, self.empty)
        }));
        values
            .into_iter()
            .collect::<Float64Chunked>()
            .into_series()
            .implode()?
            .into_series()
            .cast(&dtype)
    }
}

impl AggLists {
    /// Checks `list_length` against the input's dtype and returns the dtype of the result.
    fn checked(
        &self,
        dtype: &DataType,
    ) -> PolarsResult<DataType> {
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
        Ok(container.dtype(
            self.aggregation
                .dtype(&inner),
        ))
    }

    /// Refuses under `strict` a row with a value past `list_length`; a tail of nulls loses nothing.
    fn ensure_fits(
        &self,
        row: &Float64Chunked,
    ) -> PolarsResult<()> {
        let past = row
            .iter()
            .skip(self.list_length)
            .any(|value| value.is_some());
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
