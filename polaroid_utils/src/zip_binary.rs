//! The kernel `zip_binary`: per row, an operator of Polars applied to each pair of elements.

use polaroid_plugin::{Kernel, Kind};
use polars::prelude::{
    ChunkCompareEq,
    ChunkCompareIneq,
    DataType,
    Field,
    PlSmallStr,
    PolarsResult,
    Series,
    polars_ensure,
};
use schemars::JsonSchema;
use serde::Deserialize;

use crate::container::{
    Container,
    ensure_equal_widths,
    require_boolean_inner,
    require_float_inner,
};
use crate::inputs::exactly;
use crate::output::lists;
use crate::rows::{broadcast_len, read, row_at};

/// The input `left` in the kernel's messages.
const LEFT: &str = "zip_binary: left_column";

/// The input `right` in the kernel's messages.
const RIGHT: &str = "zip_binary: right_column";

/// A binary operator in lower case: arithmetic, `and` and `or` of Booleans, or a comparison.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum Op {
    Add,
    Sub,
    Mul,
    Div,
    And,
    Or,
    Gt,
    Ge,
    Lt,
    Le,
    Eq,
    Ne,
}

/// Applies an operator to each pair of elements of two list columns, as Polars does to two columns.
#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ZipBinary {
    /// The operator applied to each pair of elements.
    pub op: Op,
}

impl Kernel for ZipBinary {
    const NAME: &'static str = "zip_binary";
    const KIND: Kind = Kind::Elementwise;
    const INPUTS: &'static [&'static str] = &["left_column", "right_column"];

    fn field(
        &self,
        fields: &[Field],
    ) -> PolarsResult<Field> {
        let [left, right] = exactly(fields, Self::NAME)?;
        Ok(Field::new(
            PlSmallStr::EMPTY,
            self.checked(left.dtype(), right.dtype())?,
        ))
    }

    fn call(
        &self,
        inputs: &[Series],
    ) -> PolarsResult<Series> {
        let [left, right] = exactly(inputs, Self::NAME)?;
        let dtype = self.checked(left.dtype(), right.dtype())?;
        let operands = match self.op {
            Op::And | Op::Or => DataType::Boolean,
            _ => DataType::Float64,
        };
        let (left, right) = (read(left, &operands)?, read(right, &operands)?);
        let len = broadcast_len(&[left.len(), right.len()], Self::NAME)?;
        let rows = (0..len).map(|i| match (row_at(&left, i), row_at(&right, i)) {
            (Some(left), Some(right)) => self
                .zipped(left, right)
                .map(Some),
            _ => Ok(None),
        });
        lists(rows, &dtype)
    }
}

impl ZipBinary {
    /// Checks the operands' dtypes and returns the output's: an Array only if both are Arrays.
    fn checked(
        &self,
        left: &DataType,
        right: &DataType,
    ) -> PolarsResult<DataType> {
        let (left, left_inner) = self.operand(left, LEFT)?;
        let (right, right_inner) = self.operand(right, RIGHT)?;
        ensure_equal_widths(
            left,
            right,
            "zip_binary: Array operands must have equal widths",
        )?;
        let container = match (left, right) {
            (Container::Array(width), Container::Array(_)) => Container::Array(width),
            _ => Container::List,
        };
        let inner = match self.op {
            Op::Add | Op::Sub | Op::Mul | Op::Div if left_inner == right_inner => left_inner,
            Op::Add | Op::Sub | Op::Mul | Op::Div => DataType::Float64,
            _ => DataType::Boolean,
        };
        Ok(container.dtype(inner))
    }

    /// Splits the dtype of one operand: Booleans for `and` and `or`, floats for the others.
    fn operand(
        &self,
        dtype: &DataType,
        label: &str,
    ) -> PolarsResult<(Container, DataType)> {
        match self.op {
            Op::And | Op::Or => require_boolean_inner(dtype, label, " for 'and'/'or'"),
            _ => require_float_inner(dtype, label),
        }
    }

    /// Applies the operator to the pairs of one row's elements; lists of two lengths are refused.
    fn zipped(
        &self,
        left: &Series,
        right: &Series,
    ) -> PolarsResult<Series> {
        polars_ensure!(
            left.len() == right.len(),
            ComputeError: "zip_binary: a row's left and right lists differ in length ({} vs {})",
            left.len(), right.len()
        );
        Ok(match self.op {
            Op::Add => (left + right)?,
            Op::Sub => (left - right)?,
            Op::Mul => (left * right)?,
            Op::Div => (left / right)?,
            Op::And => Series::from(left.bool()? & right.bool()?),
            Op::Or => Series::from(left.bool()? | right.bool()?),
            Op::Gt => Series::from(left.gt(right)?),
            Op::Ge => Series::from(left.gt_eq(right)?),
            Op::Lt => Series::from(left.lt(right)?),
            Op::Le => Series::from(left.lt_eq(right)?),
            Op::Eq => Series::from(left.equal(right)?),
            Op::Ne => Series::from(left.not_equal(right)?),
        })
    }
}
