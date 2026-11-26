//! The columns of the channels, found one by one on an empty frame of the input's columns.

use std::collections::BTreeMap;

use polaroid_core::Refusal;
use polars::prelude::{DataFrame, DataType, Expr, Field, IntoLazy, LazyFrame, PlSmallStr, Schema};

use super::{Shape, positions};
use crate::PLOT;
use crate::spec::{Figures, Layer, Plot};

/// The columns found so far, by name, with the place in the args and the expression of each.
pub(super) struct Found<'p> {
    plot: &'p Plot,
    empty: LazyFrame,
    named: BTreeMap<PlSmallStr, (String, Option<Expr>)>,
    exprs: Vec<Expr>,
    columns: Vec<PlSmallStr>,
}

impl<'p> Found<'p> {
    /// Starts with no column found but the keys of `by` over `columns`, which no channel may take.
    pub(super) fn new(
        plot: &'p Plot,
        columns: &Schema,
    ) -> Result<Found<'p>, Refusal> {
        let mut found = Found {
            plot,
            empty: DataFrame::empty_with_schema(columns).lazy(),
            named: BTreeMap::new(),
            exprs: Vec::new(),
            columns: Vec::new(),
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
                    .named
                    .insert(field(selected, &at)?.name, (at, None));
            }
        }
        Ok(found)
    }

    /// Returns the expressions found, each once, and the name of the column of each.
    pub(super) fn columns(self) -> (Vec<Expr>, Vec<PlSmallStr>) {
        (self.exprs, self.columns)
    }

    /// Returns the column of each channel of `layer` by its name in the mark, and of each tip.
    pub(super) fn layer(
        &mut self,
        layer: &Layer,
        at: &str,
    ) -> Result<(BTreeMap<&'static str, Shape>, Vec<Shape>), Refusal> {
        let mut named = BTreeMap::new();
        for (name, expr) in positions(layer)
            .into_iter()
            .chain(
                layer
                    .hue
                    .as_ref()
                    .map(|hue| ("hue", hue)),
            )
            .chain(
                layer
                    .series
                    .as_ref()
                    .map(|series| ("series", series)),
            )
            .chain(
                layer
                    .shape
                    .as_ref()
                    .map(|shape| ("shape", shape)),
            )
            .chain(
                layer
                    .x_group
                    .as_ref()
                    .map(|group| ("x_group", group)),
            )
        {
            named.insert(name, self.shape(expr, &format!("{at}/{name}"))?);
        }
        let tips = layer
            .tip
            .iter()
            .enumerate()
            .map(|(j, tip)| self.shape(tip, &format!("{at}/tip/{j}")))
            .collect::<Result<_, _>>()?;
        Ok((named, tips))
    }

    /// Returns the shape of `expr` at `at`, if there is one.
    pub(super) fn optional(
        &mut self,
        expr: Option<&Expr>,
        at: &str,
    ) -> Result<Option<Shape>, Refusal> {
        expr.map(|expr| self.shape(expr, at))
            .transpose()
    }

    /// Returns the column of `expr` at `at`, noted once, refusing a name another channel has.
    fn shape(
        &mut self,
        expr: &Expr,
        at: &str,
    ) -> Result<Shape, Refusal> {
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
            .named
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
                self.named
                    .insert(name.clone(), (at.to_owned(), Some(expr.clone())));
                self.exprs
                    .push(expr.clone());
                self.columns
                    .push(name.clone());
            }
        }
        Ok(Shape {
            depth: depth(&dtype),
            numbers: leaf(&dtype).is_primitive_numeric(),
            names: matches!(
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
