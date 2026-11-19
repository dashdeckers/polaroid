//! The columns of a plot's rows, found from the input's columns alone.

mod rules;

use std::collections::BTreeMap;

use polaroid_core::Refusal;
use polars::prelude::{DataFrame, DataType, Expr, Field, IntoLazy, LazyFrame, PlSmallStr, Schema};

use crate::spec::{Figures, Layer, Plot};

/// The column of each channel of a plot, and what is gathered into them.
pub(crate) struct Shapes {
    /// The column of each channel, by its place in the args.
    pub channels: BTreeMap<String, Shape>,
    /// The expressions of the columns, each once.
    pub exprs: Vec<Expr>,
    /// The name of the column of each expression.
    pub columns: Vec<PlSmallStr>,
    /// The column and depth of each `colour`, whose values over the whole frame are gathered too.
    pub keys: Vec<(PlSmallStr, usize)>,
}

/// A channel's column: its name, how many lists deep it is, and whether its values are numbers.
#[derive(Clone)]
pub(crate) struct Shape {
    pub name: PlSmallStr,
    pub depth: usize,
    pub numbers: bool,
}

/// Returns every channel of `plot` with its place in the args: the title, the facets, the layers'.
pub(crate) fn channels(plot: &Plot) -> Vec<(String, &Expr)> {
    let figure = [
        ("/title", &plot.title),
        ("/facet", &plot.facet),
        ("/facet_rows", &plot.facet_rows),
    ];
    let layers = plot
        .layers
        .iter()
        .enumerate()
        .flat_map(|(i, layer)| {
            let at = move |name: &str| format!("/layers/{i}/{name}");
            let series = match layer {
                Layer::Line(line) => line.series.as_ref(),
                _ => None,
            };
            let tips = layer
                .tip()
                .iter()
                .enumerate()
                .map(move |(j, tip)| (at(&format!("tip/{j}")), tip));
            layer
                .positions()
                .into_iter()
                .map(move |(name, expr)| (at(name), expr))
                .chain(
                    layer
                        .colour()
                        .map(|colour| (at("colour"), colour)),
                )
                .chain(series.map(|series| (at("series"), series)))
                .chain(tips)
        });
    figure
        .into_iter()
        .filter_map(|(at, expr)| {
            expr.as_ref()
                .map(|expr| (at.to_owned(), expr))
        })
        .chain(layers)
        .collect()
}

/// Returns the shapes of `plot` over `columns`; a refusal is at the channel it is about.
pub(crate) fn shapes(
    plot: &Plot,
    columns: &Schema,
) -> Result<Shapes, Refusal> {
    let empty = DataFrame::empty_with_schema(columns).lazy();
    let mut named: BTreeMap<PlSmallStr, (String, Option<&Expr>)> = BTreeMap::new();
    if let Figures::By(by) = &plot.figures {
        for (i, key) in by
            .iter()
            .enumerate()
        {
            let at = format!("/figures/by/{i}");
            let field = field(
                empty
                    .clone()
                    .select([key.clone()]),
                &at,
            )?;
            named.insert(field.name, (at, None));
        }
    }
    let mut shapes = Shapes {
        channels: BTreeMap::new(),
        exprs: Vec::new(),
        columns: Vec::new(),
        keys: Vec::new(),
    };
    for (at, expr) in channels(plot) {
        let selected = field(
            empty
                .clone()
                .select([expr.clone()]),
            &at,
        )?;
        let field = match &plot.figures {
            Figures::Row => selected,
            Figures::By(by) => {
                let gathered = empty
                    .clone()
                    .group_by_stable(by)
                    .agg([expr
                        .clone()
                        .alias("plot")]);
                let field = field(gathered, &at)?;
                Field::new(selected.name, field.dtype)
            }
        };
        if field.name == "plot" {
            return Err(Refusal::at(
                &at,
                "the column `plot` is the pictures: name this one with `alias`",
            ));
        }
        match named.get(&field.name) {
            Some((_, Some(before))) if *before == expr => {}
            Some((before, _)) => {
                return Err(Refusal::at(
                    &at,
                    format!(
                        "this gives a column `{}`, as `{before}` does: name one with `alias`",
                        field.name
                    ),
                ));
            }
            None => {
                named.insert(field.name.clone(), (at.clone(), Some(expr)));
                shapes
                    .exprs
                    .push(expr.clone());
                shapes
                    .columns
                    .push(field.name.clone());
            }
        }
        let shape = Shape {
            depth: depth(field.dtype()),
            numbers: leaf(field.dtype()).is_primitive_numeric(),
            name: field.name,
        };
        shapes
            .channels
            .insert(at, shape);
    }
    rules::follows(plot, &mut shapes)?;
    Ok(shapes)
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
