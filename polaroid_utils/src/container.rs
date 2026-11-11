//! The container of a list column, a List or an Array of a width, and the rules of its dtype.

use polars::prelude::{DataType, PolarsResult, Series, polars_bail, polars_ensure};

/// The container of a column: a List, or an Array of a width.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Container {
    List,
    Array(usize),
}

impl Container {
    /// Splits a List or Array dtype into its container and inner dtype; a zero width is refused.
    pub(crate) fn split(
        dtype: &DataType,
        label: &str,
    ) -> PolarsResult<(Self, DataType)> {
        polars_ensure!(
            !has_zero_width(dtype),
            ComputeError:
            "{label}: zero-width Arrays are not supported (polars panics when \
            slicing them); use a List column for zero-length rows, got {dtype}"
        );
        match dtype {
            DataType::List(inner) => Ok((Self::List, (**inner).clone())),
            DataType::Array(inner, width) => Ok((Self::Array(*width), (**inner).clone())),
            other => polars_bail!(
                ComputeError: "{label} must be a List or Array column, got {other}"
            ),
        }
    }

    /// Returns the dtype of a column in this container with values of `inner`.
    pub(crate) fn dtype(
        self,
        inner: DataType,
    ) -> DataType {
        match self {
            Self::List => DataType::List(Box::new(inner)),
            Self::Array(width) => DataType::Array(Box::new(inner), width),
        }
    }
}

/// Returns true if an Array of width zero is in `dtype` at any depth.
fn has_zero_width(dtype: &DataType) -> bool {
    match dtype {
        DataType::Array(_, 0) => true,
        DataType::Array(inner, _) | DataType::List(inner) => has_zero_width(inner),
        _ => false,
    }
}

/// Splits a List or Array dtype whose inner dtype must be Float32 or Float64.
pub(crate) fn require_float_inner(
    dtype: &DataType,
    label: &str,
) -> PolarsResult<(Container, DataType)> {
    let (container, inner) = Container::split(dtype, label)?;
    polars_ensure!(
        matches!(inner, DataType::Float32 | DataType::Float64),
        ComputeError: "{label} must have a Float32 or Float64 inner dtype, got {dtype}"
    );
    Ok((container, inner))
}

/// Splits a List or Array dtype whose inner dtype must be Boolean; `when` names the case.
pub(crate) fn require_boolean_inner(
    dtype: &DataType,
    label: &str,
    when: &str,
) -> PolarsResult<(Container, DataType)> {
    let (container, inner) = Container::split(dtype, label)?;
    polars_ensure!(
        inner == DataType::Boolean,
        ComputeError: "{label} must have a Boolean inner dtype{when}, got {dtype}"
    );
    Ok((container, inner))
}

/// Refuses two Arrays of different widths at plan time; any other pair is checked row by row.
pub(crate) fn ensure_equal_widths(
    left: Container,
    right: Container,
    message: &str,
) -> PolarsResult<()> {
    if let (Container::Array(left), Container::Array(right)) = (left, right) {
        polars_ensure!(left == right, ComputeError: "{message}, got {left} and {right}");
    }
    Ok(())
}

/// Returns an Array column as the same List column, and any other column as it is.
pub(crate) fn as_list(column: &Series) -> PolarsResult<Series> {
    match column.dtype() {
        DataType::Array(inner, _) => column.cast(&DataType::List(inner.clone())),
        _ => Ok(column.clone()),
    }
}
