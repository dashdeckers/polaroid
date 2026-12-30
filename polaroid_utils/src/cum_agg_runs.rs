//! The kernel `cum_agg_runs`: per row, a cumulative aggregation within each run of true gates.

mod run;

use polaroid_plugin::{Kernel, Kind};
use polars::prelude::{
    BooleanChunked,
    DataType,
    Field,
    Float64Chunked,
    IntoSeries,
    PlSmallStr,
    PolarsResult,
    Series,
    polars_ensure,
};
use schemars::JsonSchema;
use serde::Deserialize;

use self::run::Run;
use crate::container::{ensure_equal_widths, require_boolean_inner, require_float_inner};
use crate::inputs::exactly;
use crate::output::lists;
use crate::rows::{broadcast_len, read, row_at};
use crate::statistic::Aggregation;

/// The input `value` in the kernel's messages.
const VALUE: &str = "cum_agg_runs: value_column";

/// The input `gate` in the kernel's messages.
const GATE: &str = "cum_agg_runs: gate_column";

/// The value of a position whose gate is not true: null, or 0.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum Outside {
    Null,
    Zero,
}

/// Aggregates each row's values so far within each run of true gates, starting over at each run.
#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CumAggRuns {
    /// The statistic of a run's values so far.
    pub aggregation: Aggregation,
    /// The value of a position whose gate is not true.
    pub outside: Outside,
}

impl Kernel for CumAggRuns {
    const NAME: &'static str = "cum_agg_runs";
    const KIND: Kind = Kind::Elementwise;
    const INPUTS: &'static [&'static str] = &["value_column", "gate_column"];

    fn field(
        &self,
        fields: &[Field],
    ) -> PolarsResult<Field> {
        let [values, gates] = exactly(fields, Self::NAME)?;
        Ok(Field::new(
            PlSmallStr::EMPTY,
            self.checked(values.dtype(), gates.dtype())?,
        ))
    }

    fn call(
        &self,
        inputs: &[Series],
    ) -> PolarsResult<Series> {
        let [values, gates] = exactly(inputs, Self::NAME)?;
        let dtype = self.checked(values.dtype(), gates.dtype())?;
        let (values, gates) = (
            read(values, &DataType::Float64)?,
            read(gates, &DataType::Boolean)?,
        );
        let len = broadcast_len(&[values.len(), gates.len()], Self::NAME)?;
        let rows = (0..len).map(|i| match (row_at(&values, i), row_at(&gates, i)) {
            (Some(values), Some(gates)) => self
                .scanned(values.f64()?, gates.bool()?)
                .map(Some),
            _ => Ok(None),
        });
        lists(rows, &dtype)
    }
}

impl CumAggRuns {
    /// Checks the dtypes and returns the output's: the container and floats of the values.
    fn checked(
        &self,
        values: &DataType,
        gates: &DataType,
    ) -> PolarsResult<DataType> {
        let (values, inner) = require_float_inner(values, VALUE)?;
        let (gates, _) = require_boolean_inner(gates, GATE, "")?;
        ensure_equal_widths(
            values,
            gates,
            "cum_agg_runs: value and gate Arrays must have equal widths",
        )?;
        Ok(values.dtype(
            self.aggregation
                .dtype(&inner),
        ))
    }

    /// Scans one row: a true gate adds its value to the run, and any other gate ends the run.
    fn scanned(
        &self,
        values: &Float64Chunked,
        gates: &BooleanChunked,
    ) -> PolarsResult<Series> {
        polars_ensure!(
            values.len() == gates.len(),
            ComputeError:
            "cum_agg_runs: a row's value and gate lists differ in length ({} vs {})",
            values.len(), gates.len()
        );
        let outside = match self.outside {
            Outside::Null => None,
            Outside::Zero => Some(0.0),
        };
        let mut run = Run::new(self.aggregation);
        Ok(values
            .iter()
            .zip(gates.iter())
            .map(|(value, gate)| match gate {
                Some(true) => run.next(value),
                _ => {
                    run = Run::new(self.aggregation);
                    outside
                }
            })
            .collect::<Float64Chunked>()
            .into_series())
    }
}
