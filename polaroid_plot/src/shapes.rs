//! The columns of a plot's rows, found from the input's columns alone.

mod channels;
mod found;
mod rules;

use polaroid_core::Refusal;
use polars::prelude::{Expr, PlSmallStr, Schema};

pub(crate) use self::channels::Channels;
use self::found::Found;
use crate::spec::Plot;

/// The column of each channel of a plot, and what is gathered into them.
pub(crate) struct Shapes {
    /// The column of the title.
    pub title: Option<Shape>,
    /// The columns of `facet` and of `facet_rows`.
    pub facets: [Option<Shape>; 2],
    /// The columns of each layer's channels, in the order of the layers.
    pub layers: Vec<Channels>,
    /// The expressions of the columns, each once.
    pub exprs: Vec<Expr>,
    /// The name of the column of each expression.
    pub columns: Vec<PlSmallStr>,
    /// The column and depth of each colour and facet key, whose values over the frame are kept.
    pub keys: Vec<(PlSmallStr, usize)>,
}

/// A channel's column: its name, how many lists deep it is, and whether its values are numbers.
#[derive(Clone)]
pub(crate) struct Shape {
    pub name: PlSmallStr,
    pub depth: usize,
    pub numbers: bool,
}

/// Returns the shapes of `plot` over `columns`; a refusal is at the channel it is about.
pub(crate) fn shapes(
    plot: &Plot,
    columns: &Schema,
) -> Result<Shapes, Refusal> {
    let mut found = Found::new(plot, columns)?;
    let title = found.optional(plot.title.as_ref(), "/title")?;
    let facets = [
        found.optional(plot.facet.as_ref(), "/facet")?,
        found.optional(
            plot.facet_rows
                .as_ref(),
            "/facet_rows",
        )?,
    ];
    let layers = plot
        .layers
        .iter()
        .enumerate()
        .map(|(i, layer)| found.layer(layer, format!("/layers/{i}")))
        .collect::<Result<_, _>>()?;
    let mut shapes = Shapes {
        title,
        facets,
        layers,
        exprs: Vec::new(),
        columns: Vec::new(),
        keys: Vec::new(),
    };
    (shapes.exprs, shapes.columns) = found.columns();
    rules::follows(plot, &mut shapes)?;
    Ok(shapes)
}
