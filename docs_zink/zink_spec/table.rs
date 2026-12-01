//! A frame of rows written as JSON, with the types polaroid's built-in `table` gives the same rows.

use polars::prelude::{
    AnyValue,
    Column,
    DataFrame,
    Field,
    PlSmallStr,
    PolarsResult,
    Series,
    polars_err,
};
use serde_json::{Map, Number, Value};

use super::Result;

/// Returns the frame of `rows`, a list of objects, its columns in the order they first come.
pub(crate) fn frame(rows: &Value) -> Result<DataFrame> {
    let rows = rows
        .as_array()
        .ok_or("the rows are a list")?
        .iter()
        .map(|row| {
            row.as_object()
                .ok_or("a row is an object")
        })
        .collect::<std::result::Result<Vec<&Map<String, Value>>, _>>()?;
    let mut names: Vec<&str> = Vec::new();
    for name in rows
        .iter()
        .flat_map(|row| row.keys())
    {
        if !names.contains(&name.as_str()) {
            names.push(name);
        }
    }
    let columns = names
        .into_iter()
        .map(|name| {
            let values: Vec<Value> = rows
                .iter()
                .map(|row| {
                    row.get(name)
                        .cloned()
                        .unwrap_or(Value::Null)
                })
                .collect();
            series(name.into(), &values).map(Column::from)
        })
        .collect::<PolarsResult<Vec<Column>>>()?;
    Ok(DataFrame::new_infer_height(columns)?)
}

/// Turns JSON values into the column `name`, refusing a list that Polars would have to cast.
fn series(
    name: PlSmallStr,
    items: &[Value],
) -> PolarsResult<Series> {
    let has_float = items
        .iter()
        .any(Value::is_f64);
    let values = items
        .iter()
        .map(|item| match item {
            Value::Number(number) if has_float => Ok(AnyValue::Float64(float(number))),
            item => any_value(item),
        })
        .collect::<PolarsResult<Vec<_>>>()?;
    let column = Series::from_any_values(name, &values, false)?;
    let cast = items
        .iter()
        .zip(&values)
        .find(|(_, value)| {
            value
                .dtype()
                .matches_schema_type(column.dtype())
                .is_err()
        });
    match cast {
        Some((item, _)) => Err(polars_err!(ComputeError:
            "the values are not of one type: `{item}` would be cast to {}; write every number of \
             the nested lists as a float if one is, and every field in every object",
            column.dtype()
        )),
        None => Ok(column),
    }
}

/// Turns a JSON value into a Polars value: a list into one list value, an object into a struct.
fn any_value(plain: &Value) -> PolarsResult<AnyValue<'static>> {
    Ok(match plain {
        Value::Null => AnyValue::Null,
        Value::Bool(truth) => AnyValue::Boolean(*truth),
        Value::Number(number) => match (number.as_i64(), number.as_u64()) {
            (Some(whole), _) => AnyValue::Int64(whole),
            (None, Some(large)) => AnyValue::UInt64(large),
            _ => AnyValue::Float64(float(number)),
        },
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

/// Returns `number` as a float.
fn float(number: &Number) -> f64 {
    number
        .as_f64()
        .unwrap_or(f64::NAN)
}
