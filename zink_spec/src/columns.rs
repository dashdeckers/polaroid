//! The columns of a plot's rows, found from the input's columns alone.

mod found;
mod kept;
mod rules;

use std::collections::BTreeMap;

use polars::prelude::{Expr, PlSmallStr, Schema};

use self::found::Found;
pub(crate) use self::kept::kept;
use crate::Error;
use crate::spec::{Field, GridAt, Limit, Panel, Plot};

/// The column of each channel of a plot, and what is gathered into them.
pub(crate) struct Columns {
    /// The column of the title.
    pub title: Option<Channel>,
    /// Each panel of the grid, row by row, with the columns read for it.
    pub grid: Vec<GridPanel>,
    /// The columns of each layer's channels, panel by panel in the order of the layers.
    pub layers: Vec<Channels>,
    /// The expressions of the columns, each once.
    pub exprs: Vec<Expr>,
    /// The name of the column of each expression.
    pub outputs: Vec<PlSmallStr>,
    /// The columns whose values or ends over the whole frame every figure is drawn with.
    pub kept: Vec<Kept>,
}

/// A panel of the grid with its place, and the columns of its facet keys, title and limits.
pub(crate) struct GridPanel {
    /// The place of the panel in the spec, such as `/panels/1/0`.
    pub at: String,
    /// The row and the column of the panel in `panels`.
    pub grid_at: GridAt,
    /// The panel as the spec writes it.
    pub args: Panel,
    /// The channels of the facet keys `facet` and `facet_rows`.
    pub keys: [Option<Channel>; 2],
    /// The column of the title.
    pub title: Option<Channel>,
    /// The column of each end of the limits of x and of y that is read from the row.
    pub limits: [[Option<Channel>; 2]; 2],
}

/// The error of a title of more than one value a figure.
const TITLE: &str = "a title is one value per figure: in groups, take one, such as with `first()`";

/// The error of a limit of more than one value a figure.
const LIMIT: &str = "a limit is one value a figure: in groups, take one, such as with `max()`";

/// The column of each channel of a layer, by its field.
pub(crate) type Fields = BTreeMap<Field, Channel>;

/// A channel's column: its name, how many lists deep it is, and whether it is numbers or names.
#[derive(Clone)]
pub(crate) struct Channel {
    pub name: PlSmallStr,
    pub depth: usize,
    pub of_numbers: bool,
    pub of_names: bool,
}

/// A column kept over the whole frame: the values of a hue, shape, facet or names, or the ends of
/// a ramp.
#[derive(Clone, PartialEq)]
pub(crate) struct Kept {
    pub name: PlSmallStr,
    pub depth: usize,
    pub ends: bool,
}

/// The columns of one layer's channels by field, and how deep its items are.
pub(crate) struct Channels {
    /// The place of the layer in the spec, such as `/layers/0`.
    pub at: String,
    /// The row and the column of the layer's panel.
    pub grid_at: GridAt,
    /// The column of each position, `hue`, `series`, `shape` and `x_group` the layer has.
    pub fields: Fields,
    /// The column of each tip.
    pub tips: Vec<Channel>,
    /// Whether an item says its positions before its tips, as a plot with `hover` asks.
    pub says_places: bool,
    /// The depth of the deepest position, which every item is at.
    pub depth: usize,
    /// The first of the deepest positions, whose lists the others follow.
    pub deepest: Field,
}

impl Channels {
    /// Returns each channel with its place in the spec: the fields, then the tips.
    pub(crate) fn places(&self) -> impl Iterator<Item = (String, &Channel)> {
        let fields = self
            .fields
            .iter()
            .map(|(field, channel)| (format!("{}/{field}", self.at), channel));
        let tips = self
            .tips
            .iter()
            .enumerate()
            .map(|(j, channel)| (format!("{}/tip/{j}", self.at), channel));
        fields.chain(tips)
    }
}

/// Returns the columns of `plot` over `schema`; an error is at the channel it is about.
pub(crate) fn columns(
    plot: &Plot,
    schema: &Schema,
) -> Result<Columns, Error> {
    let mut found = Found::new(plot, schema)?;
    let title = plot
        .title
        .as_ref()
        .map(|title| found.one(title, "/title", TITLE))
        .transpose()?;
    let mut grid = Vec::new();
    let mut kept = Vec::new();
    let mut layers = Vec::new();
    for (at, grid_at, panel) in plot.grid() {
        let [across, down] = [
            (&panel.facet, "facet"),
            (&panel.facet_rows, "facet_rows"),
        ]
        .map(|(expr, name)| found.optional(expr.as_ref(), &format!("{at}/{name}")));
        let keys = [across?, down?];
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
                let channel = found.one(expr, &place, LIMIT)?;
                if !channel.of_numbers {
                    return Err(Error::at(&place, "a limit is a number"));
                }
                *end = Some(channel);
            }
        }
        for (i, layer) in panel
            .layers
            .iter()
            .enumerate()
        {
            let place = format!("{at}/layers/{i}");
            let (fields, tips) = found.layer(layer, &place)?;
            layers.push(Channels {
                says_places: plot.hover,
                ..rules::layered(layer, (place, grid_at), fields, tips, &mut kept)?
            });
        }
        grid.push(GridPanel {
            at,
            grid_at,
            args: panel,
            keys,
            title,
            limits,
        });
    }
    let (exprs, outputs) = found.outputs();
    rules::follows(Columns {
        title,
        grid,
        layers,
        exprs,
        outputs,
        kept,
    })
}
