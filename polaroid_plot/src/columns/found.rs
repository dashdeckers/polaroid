//! The columns of the channels, found one by one on an empty frame of the input's columns.

use std::collections::BTreeMap;

use polaroid_core::Refusal;
use polars::prelude::{DataFrame, DataType, Expr, Field, IntoLazy, LazyFrame, PlSmallStr, Schema};

use super::{Channel, Fields};
use crate::PLOT;
use crate::spec::{Figures, Layer, Plot};

/// The columns found so far, by name, with the place in the args and the expression of each.
pub(super) struct Found<'p> {
    plot: &'p Plot,
    empty: LazyFrame,
    by_name: BTreeMap<PlSmallStr, (String, Option<Expr>)>,
    exprs: Vec<Expr>,
    outputs: Vec<PlSmallStr>,
}

impl<'p> Found<'p> {
    /// Starts with no column found but the keys of `by` over `schema`, which no channel may take.
    pub(super) fn new(
        plot: &'p Plot,
        schema: &Schema,
    ) -> Result<Found<'p>, Refusal> {
        let mut found = Found {
            plot,
            empty: DataFrame::empty_with_schema(schema).lazy(),
            by_name: BTreeMap::new(),
            exprs: Vec::new(),
            outputs: Vec::new(),
        };
        if let Figures::By(by) = &plot.figures {
            for (i, key) in by
                .iter()
                .enumerate()
            {
                let at = format!("/figures/by/{i}");
                let selected = found
                    .empty
                    .clone()
                    .select([key.clone()]);
                found
                    .by_name
                    .insert(field(selected, &at)?.name, (at, None));
            }
        }
        Ok(found)
    }

    /// Returns the expressions found, each once, and the name of the column of each.
    pub(super) fn outputs(self) -> (Vec<Expr>, Vec<PlSmallStr>) {
        (self.exprs, self.outputs)
    }

    /// Returns the column of each channel of `layer` by its field, and of each tip.
    pub(super) fn layer(
        &mut self,
        layer: &Layer,
        at: &str,
    ) -> Result<(Fields, Vec<Channel>), Refusal> {
        let mut fields = Fields::new();
        for (field, expr) in layer.channels() {
            fields.insert(field, self.channel(expr, &format!("{at}/{field}"))?);
        }
        let tips = layer
            .tip
            .iter()
            .enumerate()
            .map(|(j, tip)| self.channel(tip, &format!("{at}/tip/{j}")))
            .collect::<Result<_, _>>()?;
        Ok((fields, tips))
    }

    /// Returns the column of `expr` at `at`, if there is an `expr`.
    pub(super) fn optional(
        &mut self,
        expr: Option<&Expr>,
        at: &str,
    ) -> Result<Option<Channel>, Refusal> {
        expr.map(|expr| self.channel(expr, at))
            .transpose()
    }

    /// Returns the column of `expr` at `at`, refused with `why` where it is more than one value.
    pub(super) fn one(
        &mut self,
        expr: &Expr,
        at: &str,
        why: &str,
    ) -> Result<Channel, Refusal> {
        let channel = self.channel(expr, at)?;
        if channel.depth > 0 {
            return Err(Refusal::at(at, why));
        }
        Ok(channel)
    }

    /// Returns the column of `expr` at `at`, noted once, refusing a name another channel has.
    fn channel(
        &mut self,
        expr: &Expr,
        at: &str,
    ) -> Result<Channel, Refusal> {
        let selected = field(
            self.empty
                .clone()
                .select([expr.clone()]),
            at,
        )?;
        let dtype = match &self.plot.figures {
            Figures::Row => selected.dtype,
            Figures::By(by) => {
                let gathered = self
                    .empty
                    .clone()
                    .group_by_stable(by)
                    .agg([expr
                        .clone()
                        .alias(PLOT)]);
                field(gathered, at)?.dtype
            }
        };
        let name = selected.name;
        if name == PLOT {
            return Err(Refusal::at(
                at,
                "the column `plot` is the pictures: name this one with `alias`",
            ));
        }
        match self
            .by_name
            .get(&name)
        {
            Some((_, Some(before))) if before == expr => {}
            Some((before, _)) => {
                return Err(Refusal::at(
                    at,
                    format!(
                        "this gives a column `{name}`, as `{before}` does: name one with `alias`"
                    ),
                ));
            }
            None => {
                self.by_name
                    .insert(name.clone(), (at.to_owned(), Some(expr.clone())));
                self.exprs
                    .push(expr.clone());
                self.outputs
                    .push(name.clone());
            }
        }
        Ok(Channel {
            depth: depth(&dtype),
            of_numbers: leaf(&dtype).is_primitive_numeric(),
            of_names: matches!(
                leaf(&dtype),
                DataType::String
                    | DataType::Categorical(..)
                    | DataType::Enum(..)
                    | DataType::Boolean
                    | DataType::Null
            ),
            name,
        })
    }
}

/// Returns the field of the last column of `frame`, or Polars' refusal of it at `at`.
fn field(
    mut frame: LazyFrame,
    at: &str,
) -> Result<Field, Refusal> {
    let schema = frame
        .collect_schema()
        .map_err(|wrong| Refusal::at(at, wrong.to_string()))?;
    schema
        .iter()
        .last()
        .map(|(name, dtype)| Field::new(name.clone(), dtype.clone()))
        .ok_or_else(|| Refusal::at(at, "this gives no column"))
}

/// Returns how many lists deep `dtype` is.
fn depth(dtype: &DataType) -> usize {
    match dtype {
        DataType::List(inner) | DataType::Array(inner, _) => depth(inner) + 1,
        _ => 0,
    }
}

/// Returns the type of the values of `dtype`, inside its lists.
fn leaf(dtype: &DataType) -> &DataType {
    match dtype {
        DataType::List(inner) | DataType::Array(inner, _) => leaf(inner),
        leaf => leaf,
    }
}
