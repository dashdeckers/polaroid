//! The cells of a sheet as Polars' values: numbers, flags, texts, dates and errors.

use calamine::Data;
use polars::prelude::{AnyValue, DataType, TimeUnit};

/// Returns the milliseconds of an Excel serial date since 1970, as calamine's `as_datetime` counts.
fn since_1970(
    serial: f64,
    is_1904: bool,
) -> i64 {
    let days = serial + if is_1904 { 1462.0 } else { 0.0 };
    let days = if days >= 60.0 { days } else { days + 1.0 };
    (days * 86_400_000.0).round() as i64 - 25_569 * 86_400_000
}

/// Returns a cell as a value: a whole number as one, a date as a datetime, an error as its text.
pub(super) fn value(
    cell: Option<&Data>,
    is_1904: bool,
) -> AnyValue<'static> {
    match cell {
        None | Some(Data::Empty) => AnyValue::Null,
        Some(Data::Int(n)) => AnyValue::Int64(*n),
        Some(Data::Float(x)) if x.fract() == 0.0 && x.abs() < 2f64.powi(63) => {
            AnyValue::Int64(*x as i64)
        }
        Some(Data::Float(x)) => AnyValue::Float64(*x),
        Some(Data::Bool(b)) => AnyValue::Boolean(*b),
        Some(Data::DateTime(d)) if d.is_duration() => AnyValue::Duration(
            (d.as_f64() * 86_400_000.0).round() as i64,
            TimeUnit::Milliseconds,
        ),
        Some(Data::DateTime(d)) => AnyValue::Datetime(
            since_1970(d.as_f64(), is_1904),
            TimeUnit::Milliseconds,
            None,
        ),
        Some(Data::String(s) | Data::DateTimeIso(s) | Data::DurationIso(s)) => {
            AnyValue::StringOwned(s.into())
        }
        Some(Data::Error(e)) => AnyValue::StringOwned(e.to_string().into()),
    }
}

/// Returns the kind of a cell's value, numbers whole or not being one kind, and none for a null.
pub(super) fn cell_kind(value: &AnyValue) -> Option<DataType> {
    match value {
        AnyValue::Null => None,
        AnyValue::Int64(_) | AnyValue::Float64(_) => Some(DataType::Float64),
        other => Some(other.dtype()),
    }
}
