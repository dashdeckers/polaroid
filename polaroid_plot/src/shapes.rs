//! The columns of a plot's rows, found from the input's columns alone.

mod found;
mod kept;
mod rules;

use std::collections::BTreeMap;

use polaroid_core::Refusal;
use polars::prelude::{Expr, PlSmallStr, Schema};

use self::found::Found;
pub(crate) use self::kept::kept;
use crate::spec::{Field, Limit, Panel, Plot};

/// The column of each channel of a plot, and what is gathered into them.
pub(crate) struct Shapes {
    /// The column of the title.
    pub title: Option<Shape>,
    /// Each panel of the grid, row by row, with the columns read for it.
    pub grid: Vec<GridPanel>,
    /// The columns of each layer's channels, panel by panel in the order of the layers.
    pub layers: Vec<Channels>,
    /// The expressions of the columns, each once.
    pub exprs: Vec<Expr>,
    /// The name of the column of each expression.
    pub columns: Vec<PlSmallStr>,
    /// The keys whose values over the whole frame every figure is drawn with.
    pub keys: Vec<Key>,
}

/// A panel of the grid, its place and cell, and the columns of its facets, title and limits.
pub(crate) struct GridPanel {
    /// The place of the panel in the args, such as `/panels/1/0`.
    pub at: String,
    /// The row and the column of the panel in the grid.
    pub cell: (usize, usize),
    /// The panel as the args write it.
    pub args: Panel,
    /// The columns of `facet` and `facet_rows`.
    pub facets: [Option<Shape>; 2],
    /// The column of the title.
    pub title: Option<Shape>,
    /// The column of each end of the limits of x and of y that is read from the row.
    pub limits: [[Option<Shape>; 2]; 2],
}

/// The refusal of a title of more than one value a figure.
const TITLE: &str = "a title is one value per figure: in groups, take one, such as with `first()`";

/// The refusal of a limit of more than one value a figure.
const LIMIT: &str = "a limit is one value a figure: in groups, take one, such as with `max()`";

/// The column of each channel of a layer, by its field.
pub(crate) type Fields = BTreeMap<Field, Shape>;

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
    pub named: Fields,
    /// The column of each tip.
    pub tips: Vec<Shape>,
    /// The depth of the deepest position, which every item is at.
    pub depth: usize,
    /// The first of the deepest positions, whose lists the others follow.
    pub deepest: Field,
}

impl Channels {
    /// Returns each channel with its place in the args: the named ones, then the tips.
    pub(crate) fn places(&self) -> impl Iterator<Item = (String, &Shape)> {
        let named = self
            .named
            .iter()
            .map(|(field, shape)| (format!("{}/{field}", self.at), shape));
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
    let title = plot
        .title
        .as_ref()
        .map(|title| found.one(title, "/title", TITLE))
        .transpose()?;
    let mut grid = Vec::new();
    let mut keys = Vec::new();
    let mut layers = Vec::new();
    for (at, cell, panel) in plot.grid() {
        let [columns, rows] = [
            (&panel.facet, "facet"),
            (&panel.facet_rows, "facet_rows"),
        ]
        .map(|(expr, name)| found.optional(expr.as_ref(), &format!("{at}/{name}")));
        let facets = [columns?, rows?];
        let title = panel
            .title
            .as_ref()
            .map(|title| found.one(title, &format!("{at}/title"), TITLE))
            .transpose()?;
        let mut limits = [[None, None], [None, None]];
        for (ends, (axis, name)) in limits
            .iter_mut()
            .zip([
                (&panel.x_axis, "x_axis"),
                (&panel.y_axis, "y_axis"),
            ])
        {
            for (i, (end, limit)) in ends
                .iter_mut()
                .zip(
                    axis.limits
                        .iter()
                        .flatten(),
                )
                .enumerate()
            {
                let Limit::Expr(expr) = limit else {
                    continue;
                };
                let place = format!("{at}/{name}/limits/{i}");
                let shape = found.one(expr, &place, LIMIT)?;
                if !shape.numbers {
                    return Err(Refusal::at(&place, "a limit is a number"));
                }
                *end = Some(shape);
            }
        }
        for (i, layer) in panel
            .layers
            .iter()
            .enumerate()
        {
            let place = format!("{at}/layers/{i}");
            let (named, tips) = found.layer(layer, &place)?;
            layers.push(rules::layered(
                layer,
                (place, cell),
                named,
                tips,
                &mut keys,
            )?);
        }
        grid.push(GridPanel {
            at,
            cell,
            args: panel,
            facets,
            title,
            limits,
        });
    }
    let (exprs, columns) = found.columns();
    rules::follows(Shapes {
        title,
        grid,
        layers,
        exprs,
        columns,
        keys,
    })
}
