//! The kernel `apply_interp`: per row, `y` over `x` read off at the points `xp`, as numpy.interp.

use interp::{InterpMode, interp_slice};
use polaroid_plugin::{Kernel, Kind};
use polars::prelude::{DataType, Field, PlSmallStr, PolarsResult, Series, polars_ensure};
use schemars::JsonSchema;
use serde::Deserialize;

use crate::container::{ensure_equal_widths, require_float_inner};
use crate::inputs::exactly;
use crate::transform::transform;

/// The input `x` in the kernel's messages.
const X: &str = "apply_interp: x_column";

/// The input `y` in the kernel's messages.
const Y: &str = "apply_interp: y_column";

/// The input `xp` in the kernel's messages.
const XP: &str = "apply_interp: xp_column";

/// Interpolates `y` over `x` linearly at the points `xp`; past the ends of `x` it is the end's `y`.
#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ApplyInterp {
    /// If true, a row whose `x` goes down is refused, NaN aside.
    pub strict: bool,
}

impl Kernel for ApplyInterp {
    const NAME: &'static str = "apply_interp";
    const KIND: Kind = Kind::Elementwise;
    const INPUTS: &'static [&'static str] = &[
        "x_column",
        "y_column",
        "xp_column",
    ];

    fn field(
        &self,
        fields: &[Field],
    ) -> PolarsResult<Field> {
        let [x, y, xp] = exactly(fields, Self::NAME)?;
        Ok(Field::new(
            PlSmallStr::EMPTY,
            self.checked(x.dtype(), y.dtype(), xp.dtype())?,
        ))
    }

    fn call(
        &self,
        inputs: &[Series],
    ) -> PolarsResult<Series> {
        let [x, y, xp] = exactly(inputs, Self::NAME)?;
        let dtype = self.checked(x.dtype(), y.dtype(), xp.dtype())?;
        transform(
            Self::NAME,
            [x, y, xp],
            [false, false, true],
            &dtype,
            |[x, y, xp]| {
                polars_ensure!(
                    x.len() == y.len(),
                    ComputeError: "apply_interp: x and y lists differ in length ({} vs {})",
                    x.len(), y.len()
                );
                if self.strict {
                    ensure_non_decreasing(x)?;
                }
                Ok(interp_slice(x, y, xp, &InterpMode::FirstLast))
            },
        )
    }
}

impl ApplyInterp {
    /// Checks the dtypes and returns the output's: the container of `xp`, the floats of `y`.
    fn checked(
        &self,
        x: &DataType,
        y: &DataType,
        xp: &DataType,
    ) -> PolarsResult<DataType> {
        let (x, _) = require_float_inner(x, X)?;
        let (y, inner) = require_float_inner(y, Y)?;
        ensure_equal_widths(x, y, "apply_interp: x and y Arrays must have equal widths")?;
        let (xp, _) = require_float_inner(xp, XP)?;
        Ok(xp.dtype(inner))
    }
}

/// Refuses `x` if a value is below the last value before it that is not NaN.
fn ensure_non_decreasing(x: &[f64]) -> PolarsResult<()> {
    x.iter()
        .filter(|x| !x.is_nan())
        .try_fold(f64::NEG_INFINITY, |last, &x| {
            polars_ensure!(
                x >= last,
                ComputeError:
                "apply_interp: x_column must be non-decreasing with \
                strict=true, found {last} followed by {x}"
            );
            Ok(x)
        })
        .map(drop)
}
