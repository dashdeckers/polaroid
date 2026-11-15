//! Casts: working out an expression where a number, a text or a flag is taken.

use std::fmt;

use polars::prelude::*;
use serde::Deserialize;
use serde_json::{Number, Value};

use crate::fault::{Pointer, caught};
use crate::schema;

/// The kind of thing a place in the args takes, read from its schema.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Taken {
    Expression,
    Text,
    Number,
    Flag,
    List,
    /// Nothing at all: the schema `false`.
    Nothing,
    /// Any JSON: an object, or a place whose schema says nothing.
    Any,
}

impl Taken {
    /// Reads the kind a place takes from its schema, following `$ref`s into `defs`.
    pub(super) fn of(
        defs: &Value,
        schema: &Value,
    ) -> Taken {
        let taken = schema::open(defs, schema);
        match schema::json_type(taken) {
            _ if schema::is_expr(defs, schema) => Taken::Expression,
            _ if taken == &Value::Bool(false) => Taken::Nothing,
            _ if taken["allOf"].is_array() => taken["allOf"]
                .as_array()
                .into_iter()
                .flatten()
                .map(|schema| Taken::of(defs, schema))
                .find(|taken| *taken != Taken::Any)
                .unwrap_or(Taken::Any),
            "string" => Taken::Text,
            "number" | "integer" => Taken::Number,
            "boolean" => Taken::Flag,
            "array" => Taken::List,
            _ => Taken::Any,
        }
    }

    /// Checks that `given` is of this kind; for an expression, that Polars can read it.
    pub(super) fn takes(
        self,
        given: &Value,
    ) -> bool {
        match self {
            Taken::Expression => Expr::deserialize(given).is_ok(),
            Taken::Text => given.is_string(),
            Taken::Number => given.is_number(),
            Taken::Flag => given.is_boolean(),
            Taken::List => given.is_array(),
            Taken::Nothing => false,
            Taken::Any => true,
        }
    }
}

impl fmt::Display for Taken {
    fn fmt(
        &self,
        f: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        f.write_str(match self {
            Taken::Expression => "an expression",
            Taken::Text => "text",
            Taken::Number => "a number",
            Taken::Flag => "true or false",
            Taken::List => "a list",
            Taken::Nothing => "nothing",
            Taken::Any => "anything",
        })
    }
}

/// Works out an expression at `at` where the schema takes a number, a text or a flag.
pub(super) fn cast(
    value: &mut Value,
    named: &str,
    at: &Pointer,
    schema: &Value,
    defs: &Value,
) -> Result<(), String> {
    let Some(place) = schema::field(defs, schema, at) else {
        return Ok(());
    };
    let taken = Taken::of(defs, place);
    if !matches!(taken, Taken::Number | Taken::Text | Taken::Flag) {
        return Ok(());
    }
    let is_whole = schema::json_type(schema::open(defs, place)) == "integer";
    let field = at
        .as_str()
        .trim_start_matches('/');
    let missed = |what: &str| Err(format!("{named} is {what}, which `{field}` takes"));
    let worked = match worked_out(value) {
        Some(Err(kind)) => return Err(cast_it(named, &kind, field, taken)),
        worked => worked.and_then(Result::ok),
    };
    *value = match (taken, worked) {
        (Taken::Number, Some(Value::Number(number))) if is_whole => match whole(&number) {
            Some(whole) => whole.into(),
            None => return missed("no whole number"),
        },
        (Taken::Number, Some(number @ Value::Number(_))) => number,
        (Taken::Number, _) => return missed("no number"),
        (Taken::Text, Some(text @ Value::String(_))) => text,
        (Taken::Text, _) => return missed("no text"),
        (Taken::Flag, Some(truth @ Value::Bool(_))) => truth,
        _ => return missed("not true or false"),
    };
    Ok(())
}

/// Writes the reason for refusing a result that is no number, text or flag, with the cast to add.
fn cast_it(
    named: &str,
    kind: &DataType,
    field: &str,
    taken: Taken,
) -> String {
    let into = match taken {
        Taken::Number => "a float",
        Taken::Text => "text",
        _ => "a boolean",
    };
    let kind = kind.to_string();
    let a = match kind.starts_with(['a', 'e', 'i', 'o', 'u']) {
        true => "an",
        false => "a",
    };
    format!("{named} is {a} {kind}, and `{field}` takes {taken}: cast it to {into}")
}

/// Returns `number` as a whole number of 64 bits, so `6.0` as `6`, if it is one.
fn whole(number: &Number) -> Option<i64> {
    let float = number.as_f64()?;
    let bound = 2f64.powi(63);
    let fits = float.fract() == 0.0 && (-bound..bound).contains(&float);
    number
        .as_i64()
        .or(fits.then_some(float as i64))
}

/// Evaluates `expression` on an empty frame and returns its single value, or the result's kind.
fn worked_out(expression: &Value) -> Option<Result<Value, DataType>> {
    let expression = Expr::deserialize(expression).ok()?;
    let counts_rows = (&expression)
        .into_iter()
        .any(|part| matches!(part, Expr::Len));
    if counts_rows {
        return None;
    }
    let frame = caught(|| {
        DataFrame::empty()
            .lazy()
            .select([expression.alias("value")])
            .collect()
    })
    .ok()?
    .ok()?;
    let column = frame
        .column("value")
        .ok()?;
    if column.len() != 1 {
        return None;
    }
    Some(plain(&column.get(0).ok()?))
}

/// Turns a column value into JSON, or returns its type if JSON has no such value.
fn plain(value: &AnyValue) -> Result<Value, DataType> {
    Ok(match value {
        AnyValue::Null | AnyValue::List(_) | AnyValue::Struct(..) | AnyValue::StructOwned(_) => {
            Value::Null
        }
        AnyValue::Boolean(truth) => (*truth).into(),
        AnyValue::String(text) => (*text).into(),
        AnyValue::StringOwned(text) => text.as_str().into(),
        value if value.is_integer() => value
            .extract::<i64>()
            .map(Value::from)
            .or_else(|| {
                value
                    .extract::<u64>()
                    .map(Value::from)
            })
            .unwrap_or_default(),
        value if value.is_float() => value
            .extract::<f64>()
            .and_then(Number::from_f64)
            .map_or(Value::Null, Value::Number),
        value => return Err(value.dtype()),
    })
}
