//! An end of an axis: a number, or an expression read from the row of each figure.

use std::fmt;

use polars::prelude::Expr;
use schemars::JsonSchema;
use serde::de::value::{MapAccessDeserializer, StrDeserializer};
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer};

/// An end of an axis: a number, or an expression of one value a figure, read from its row.
#[derive(Clone, PartialEq, JsonSchema)]
#[serde(untagged)]
#[schemars(rename = "AxisLimit")]
pub enum Limit {
    Number(f64),
    Expr(Expr),
}

impl Limit {
    /// Returns the number, if the limit is one.
    pub(crate) fn number(&self) -> Option<f64> {
        match self {
            Limit::Number(number) => Some(*number),
            Limit::Expr(_) => None,
        }
    }
}

impl<'de> Deserialize<'de> for Limit {
    /// Reads a number as a number and anything else as Polars' expression, buffering nothing.
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Limit, D::Error> {
        deserializer.deserialize_any(LimitVisitor)
    }
}

/// The reader of a limit in the args: a number, or else Polars' expression.
struct LimitVisitor;

impl<'de> Visitor<'de> for LimitVisitor {
    type Value = Limit;

    /// Names what a limit is.
    fn expecting(
        &self,
        formatter: &mut fmt::Formatter,
    ) -> fmt::Result {
        formatter.write_str("a number or a Polars expression")
    }

    /// Reads a float.
    fn visit_f64<E: Error>(
        self,
        number: f64,
    ) -> Result<Limit, E> {
        Ok(Limit::Number(number))
    }

    /// Reads an integer as the float it is.
    fn visit_i64<E: Error>(
        self,
        number: i64,
    ) -> Result<Limit, E> {
        Ok(Limit::Number(number as f64))
    }

    /// Reads an unsigned integer as the float it is.
    fn visit_u64<E: Error>(
        self,
        number: u64,
    ) -> Result<Limit, E> {
        Ok(Limit::Number(number as f64))
    }

    /// Reads an expression written as a text, such as `"Len"`.
    fn visit_str<E: Error>(
        self,
        text: &str,
    ) -> Result<Limit, E> {
        Expr::deserialize(StrDeserializer::new(text)).map(Limit::Expr)
    }

    /// Reads an expression written as an object.
    fn visit_map<A: MapAccess<'de>>(
        self,
        map: A,
    ) -> Result<Limit, A::Error> {
        Expr::deserialize(MapAccessDeserializer::new(map)).map(Limit::Expr)
    }
}
