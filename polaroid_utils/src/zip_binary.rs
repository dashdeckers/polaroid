//! The kernel `zip_binary`: per row, an operator of Polars applied to each pair of elements.

use polars::prelude::{
    ChunkCompareEq,
    ChunkCompareIneq,
    DataType,
    Field,
    IntoSeries,
    PlSmallStr,
    PolarsResult,
    Series,
    polars_ensure,
};
use serde::Deserialize;

use crate::container::{
    Container,
    ensure_equal_widths,
    require_boolean_inner,
    require_float_inner,
};
use crate::kernel::{Kernel, Kind, exactly};
use crate::output::lists;
use crate::rows::{broadcast_len, read, row_at};

/// The input `left` in the kernel's messages.
const LEFT: &str = "zip_binary: left_column";

/// The input `right` in the kernel's messages.
const RIGHT: &str = "zip_binary: right_column";

/// A binary operator in lower case: arithmetic, `and` and `or` of Booleans, or a comparison.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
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
#[derive(Debug, Clone, Deserialize)]
pub struct ZipBinary {
    /// The operator applied to each pair of elements.
    pub op: Op,
}

impl Kernel for ZipBinary {
    const NAME: &'static str = "zip_binary";
    const KIND: Kind = Kind::Elementwise;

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
        let operands = self.operands();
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
    /// Returns the dtype the operands are read as: Booleans for `and` and `or`, else f64.
    fn operands(&self) -> DataType {
        match self.op {
            Op::And | Op::Or => DataType::Boolean,
            _ => DataType::Float64,
        }
    }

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
        let float32 = left_inner == DataType::Float32 && right_inner == DataType::Float32;
        let inner = match self.op {
            Op::Add | Op::Sub | Op::Mul | Op::Div if float32 => DataType::Float32,
            Op::Add | Op::Sub | Op::Mul | Op::Div => DataType::Float64,
            _ => DataType::Boolean,
        };
        Ok(container.dtype(inner))
    }

    /// Splits the dtype of one operand, whose values must be those the operator reads.
    fn operand(
        &self,
        dtype: &DataType,
        label: &str,
    ) -> PolarsResult<(Container, DataType)> {
        match self.operands() {
            DataType::Boolean => require_boolean_inner(dtype, label, " for 'and'/'or'"),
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
        let booleans = match self.op {
            Op::Add => return left + right,
            Op::Sub => return left - right,
            Op::Mul => return left * right,
            Op::Div => return left / right,
            Op::And => left.bool()? & right.bool()?,
            Op::Or => left.bool()? | right.bool()?,
            Op::Gt => left.gt(right)?,
            Op::Ge => left.gt_eq(right)?,
            Op::Lt => left.lt(right)?,
            Op::Le => left.lt_eq(right)?,
            Op::Eq => left.equal(right)?,
            Op::Ne => left.not_equal(right)?,
        };
        Ok(booleans.into_series())
    }
}
