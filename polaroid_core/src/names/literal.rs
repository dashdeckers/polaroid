//! Turning a value under `Literal` into a Polars literal.

use polars::prelude::*;
use serde::Deserialize;
use serde_json::{Number, Value};

/// Turns the value `plain` into a Polars literal, as JSON; `named` is used in reasons.
pub(super) fn literal(
    plain: &Value,
    named: &str,
) -> Result<Value, String> {
    let literal = match plain {
        Value::Object(_) if Expr::deserialize(plain).is_ok() => {
            return Err(format!("`{named}` is an expression, which is no literal"));
        }
        Value::Array(_) | Value::Object(_) => match any_value(plain) {
            Ok(AnyValue::List(series)) => lit(series),
            Ok(value) => lit(Scalar::new(value.dtype(), value)),
            Err(_) => {
                return Err(format!(
                    "`{named}` is no list of one kind, which a literal takes"
                ));
            }
        },
        Value::String(text) => lit(text.as_str()),
        Value::Bool(truth) => lit(*truth),
        Value::Null => lit(NULL),
        Value::Number(number) => match number.as_i64() {
            Some(whole) => lit(whole),
            None => lit(float(number)),
        },
    };
    serde_json::to_value(literal).map_err(|e| format!("`{named}`: {e}"))
}

/// Turns plain JSON into a Polars value: a list into one list value, an object into a struct.
fn any_value(plain: &Value) -> PolarsResult<AnyValue<'static>> {
    Ok(match plain {
        Value::Null => AnyValue::Null,
        Value::Bool(truth) => AnyValue::Boolean(*truth),
        Value::Number(number) => number
            .as_i64()
            .map_or_else(|| AnyValue::Float64(float(number)), AnyValue::Int64),
        Value::String(text) => AnyValue::StringOwned(text.into()),
        Value::Array(items) => AnyValue::List(series(PlSmallStr::EMPTY, items)?),
        Value::Object(fields) => {
            let values = fields
                .values()
                .map(any_value)
                .collect::<PolarsResult<Vec<_>>>()?;
            let fields = fields
                .keys()
                .zip(&values)
                .map(|(name, value)| Field::new(name.as_str().into(), value.dtype()))
                .collect();
            AnyValue::StructOwned(Box::new((values, fields)))
        }
    })
}

/// Turns a list of plain JSON values into the column `name`, every number a float if one is.
pub fn series(
    name: PlSmallStr,
    items: &[Value],
) -> PolarsResult<Series> {
    let has_float = items
        .iter()
        .any(Value::is_f64);
    let items = items
        .iter()
        .map(|item| match item {
            Value::Number(number) if has_float => Ok(AnyValue::Float64(float(number))),
            item => any_value(item),
        })
        .collect::<PolarsResult<Vec<_>>>()?;
    Series::from_any_values(name, &items, true)
}

/// Returns `number` as a float.
fn float(number: &Number) -> f64 {
    number
        .as_f64()
        .unwrap_or(f64::NAN)
}
