//! The columns of a plot's rows, found from the input's columns alone.

mod found;
mod rules;

use std::collections::BTreeMap;

use polaroid_core::Refusal;
use polars::prelude::{ExplodeOptions, Expr, PlSmallStr, Schema, col, lit};

use self::found::Found;
use crate::spec::{Field, Layer, Limit, Plot};

/// The column of each channel of a plot, and what is gathered into them.
pub(crate) struct Shapes {
    /// The column of the title.
    pub title: Option<Shape>,
    /// The column of each value read from the row by its place: a limit or a panel's title.
    pub ones: BTreeMap<String, Shape>,
    /// The columns of `facet` and of `facet_rows` of each panel.
    pub facets: Vec<Split>,
    /// The columns of each layer's channels, panel by panel in the order of the layers.
    pub layers: Vec<Channels>,
    /// The expressions of the columns, each once.
    pub exprs: Vec<Expr>,
    /// The name of the column of each expression.
    pub columns: Vec<PlSmallStr>,
    /// The keys whose values over the whole frame every figure is drawn with.
    pub keys: Vec<Key>,
}

/// The columns of a panel's `facet` and `facet_rows`, after its place and its row and column.
pub(crate) type Split = (String, (usize, usize), [Option<Shape>; 2]);

/// A channel's column: its name, how many lists deep it is, and whether it is numbers or names.
#[derive(Clone)]
pub(crate) struct Shape {
    pub name: PlSmallStr,
    pub depth: usize,
    pub numbers: bool,
    pub names: bool,
}

/// A key kept over the whole frame: the values of a hue or facet, or the two ends of a ramp.
#[derive(Clone, PartialEq)]
pub(crate) struct Key {
    pub name: PlSmallStr,
    pub depth: usize,
    pub ends: bool,
}

/// The columns of one layer's channels by their names in the mark, and how deep its items are.
pub(crate) struct Channels {
    /// The place of the layer in the args, such as `/layers/0`.
    pub at: String,
    /// The row and the column of the layer's panel.
    pub cell: (usize, usize),
    /// The column of each position, `hue`, `series`, `shape` and `x_group` the layer has.
    pub named: BTreeMap<&'static str, Shape>,
    /// The column of each tip.
    pub tips: Vec<Shape>,
    /// The depth of the deepest position, which every item is at.
    pub depth: usize,
    /// The name of the first of the deepest positions, whose lists the others follow.
    pub deepest: &'static str,
}

impl Channels {
    /// Returns each channel with its place in the args: the named ones, then the tips.
    pub(crate) fn places(&self) -> impl Iterator<Item = (String, &Shape)> {
        let named = self
            .named
            .iter()
            .map(|(name, shape)| (format!("{}/{name}", self.at), shape));
        let tips = self
            .tips
            .iter()
            .enumerate()
            .map(|(j, shape)| (format!("{}/tip/{j}", self.at), shape));
        named.chain(tips)
    }
}

/// Returns the shapes of `plot` over `columns`; a refusal is at the channel it is about.
pub(crate) fn shapes(
    plot: &Plot,
    columns: &Schema,
) -> Result<Shapes, Refusal> {
    let mut found = Found::new(plot, columns)?;
    let title = found.optional(plot.title.as_ref(), "/title")?;
    let mut facets = Vec::new();
    let mut ones = BTreeMap::new();
    let mut keys = Vec::new();
    let mut layers = Vec::new();
    for (place, cell, panel) in plot.grid() {
        let [columns, rows] = [
            (&panel.facet, "facet"),
            (&panel.facet_rows, "facet_rows"),
        ]
        .map(|(expr, name)| found.optional(expr.as_ref(), &format!("{place}/{name}")));
        facets.push((place.clone(), cell, [columns?, rows?]));
        let at = format!("{place}/title");
        if let Some(title) = found.optional(panel.title.as_ref(), &at)? {
            if title.depth > 0 {
                let why =
                    "a title is one value per figure: in groups, take one, such as with `first()`";
                return Err(Refusal::at(&at, why));
            }
            ones.insert(at, title);
        }
        for (axis, name) in [
            (&panel.x_axis, "x_axis"),
            (&panel.y_axis, "y_axis"),
        ] {
            for (i, limit) in axis
                .limits
                .iter()
                .flatten()
                .enumerate()
            {
                let Limit::Expr(expr) = limit else {
                    continue;
                };
                let at = format!("{place}/{name}/limits/{i}");
                let Some(shape) = found.optional(Some(expr), &at)? else {
                    continue;
                };
                if shape.depth > 0 {
                    let why =
                        "a limit is one value a figure: in groups, take one, such as with `max()`";
                    return Err(Refusal::at(&at, why));
                }
                if !shape.numbers {
                    return Err(Refusal::at(&at, "a limit is a number"));
                }
                ones.insert(at, shape);
            }
        }
        for (i, mark) in panel
            .layers
            .iter()
            .enumerate()
        {
            let at = format!("{place}/layers/{i}");
            let (named, tips) = found.layer(mark, &at)?;
            layers.push(rules::layered(mark, (at, cell), named, tips, &mut keys)?);
        }
    }
    let (exprs, columns) = found.columns();
    rules::follows(Shapes {
        title,
        ones,
        facets,
        layers,
        exprs,
        columns,
        keys,
    })
}

/// Returns the positions `layer` gives, by name, in the order of its mark's row.
fn positions(layer: &Layer) -> Vec<(&'static str, &Expr)> {
    layer
        .mark
        .row()
        .takes
        .iter()
        .filter_map(|&field| {
            let expr = match field {
                Field::X => layer.x.as_ref(),
                Field::X2 => layer.x2.as_ref(),
                Field::Y => layer.y.as_ref(),
                Field::Y2 => layer.y2.as_ref(),
                Field::Hue
                | Field::Series
                | Field::Tip
                | Field::Colour
                | Field::Opacity
                | Field::Linewidth
                | Field::Dash
                | Field::Size
                | Field::Shape
                | Field::Marker
                | Field::Fillstyle
                | Field::Dodge
                | Field::XGroup => None,
            }?;
            Some((field.into(), expr))
        })
        .collect()
}

/// Returns each key over the whole frame, named by its place: texts each once, numbers' two ends.
pub(crate) fn kept(keys: &[Key]) -> Vec<Expr> {
    let flat = ExplodeOptions {
        empty_as_null: false,
        keep_nulls: false,
    };
    keys.iter()
        .enumerate()
        .map(|(i, key)| {
            let values =
                (0..key.depth).fold(col(key.name.clone()), |values, _| values.explode(flat));
            let values = match key.ends {
                false => values.unique_stable(),
                true => ends(values),
            };
            values
                .implode(true)
                .alias(i.to_string())
        })
        .collect()
}

/// Returns the least of `values`, the least above 0, for a log ramp, and the greatest.
fn ends(values: Expr) -> Expr {
    let positive = values
        .clone()
        .filter(
            values
                .clone()
                .gt(lit(0.0)),
        )
        .min();
    values
        .clone()
        .min()
        .append(positive, false)
        .append(values.max(), false)
}
