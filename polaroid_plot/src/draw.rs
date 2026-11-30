//! One figure of Zink drawn from one row of the gathered frame.

mod axes;
mod bars;
mod cells;
mod colours;
mod dots;
mod facets;
mod groups;
mod items;
mod layers;
mod legends;
mod names;
mod picture;
mod ramp;
mod row;
mod scales;
mod segments;
mod spans;
mod tracks;

use polaroid_core::Refusal;
use polars::prelude::{DataFrame, IntoLazy, PolarsResult, Schema};
use zink_figure::theme::{Context, Style};
use zink_figure::{Figure, Theme as Themed};

use self::axes::axes;
use self::colours::Colours;
use self::facets::Facets;
use self::layers::Scene;
pub use self::picture::picture;
pub(crate) use self::picture::{guarded, pictured};
pub(crate) use self::row::Row;
use self::scales::FigureScales;
use self::tracks::Tracks;
use crate::shapes::{Channels, Shapes, kept, shapes};
use crate::spec::{Plot, Theme};
use crate::valid::valid;
use crate::value::Value;

/// The room for vertical tick labels, in widths of the digit 0, the same on a screen and in a file.
const ROOM: f64 = 2.0;

/// Returns the figure of each row of `rows` over an input of `columns`, its args judged first.
pub fn draw(
    plot: &Plot,
    columns: &Schema,
    rows: &DataFrame,
) -> Result<Vec<Figure<'static>>, Refusal> {
    let (shapes, keys) = prepared(plot, columns, rows)?;
    (0..rows.height())
        .map(|row| {
            let read = Row::read(&shapes, |name| rows.column(name), row, keys.clone())?;
            figure(plot, &shapes, &read)
        })
        .collect()
}

/// Returns the shapes of `plot` over `columns` and its keys over every row, its args judged first.
pub(super) fn prepared(
    plot: &Plot,
    columns: &Schema,
    rows: &DataFrame,
) -> Result<(Shapes, Vec<Value>), Refusal> {
    valid(plot)?;
    let shapes = shapes(plot, columns)?;
    let kept = rows
        .clone()
        .lazy()
        .select(kept(&shapes.keys))
        .collect()?;
    let keys = kept
        .columns()
        .iter()
        .map(|column| Value::of(column, 0))
        .collect::<PolarsResult<Vec<_>>>()?;
    Ok((shapes, keys))
}

/// Returns the figure of `row`: its scales, panels, layers, axes, title and legends.
pub(crate) fn figure(
    plot: &Plot,
    shapes: &Shapes,
    row: &Row,
) -> Result<Figure<'static>, Refusal> {
    let mut figure = Figure::new();
    figure
        .theme(theme(plot))
        .axis_room(ROOM);
    if let Some(title) = shapes
        .title
        .as_ref()
        .and_then(|title| row.value(title))
    {
        figure.title(title.text());
    }
    let colours = Colours::new(plot, shapes, row, &mut figure);
    let all: Vec<Facets> = shapes
        .grid
        .iter()
        .map(|panel| Facets::new(panel, row))
        .collect();
    let tracks = Tracks::new(plot, &all)?;
    figure.layout(tracks.grid(plot));
    let mut scales = FigureScales::new(plot, shapes, row, &all)?;
    for facets in &all {
        let panel = facets.panel;
        let faceted = facets.counts() != [None, None];
        facets.titles(&tracks, &mut figure);
        if let Some(title) = panel
            .title
            .as_ref()
            .and_then(|title| row.value(title))
        {
            figure
                .panel_at(tracks.cell(panel.cell, (0, 0)))
                .title(title.text());
        }
        let drawn = scales.facets(plot, facets, (&tracks, row), &mut figure)?;
        let own: Vec<&Channels> = shapes
            .layers
            .iter()
            .filter(|channels| channels.cell == panel.cell)
            .collect();
        let scene = Scene {
            row,
            colours: &colours,
            scales: &drawn,
            facets,
        };
        for (layer, channels) in panel
            .args
            .layers
            .iter()
            .zip(&own)
        {
            layers::layer(&scene, layer, channels, &mut figure)?;
        }
        axes(panel, &own, &drawn, faceted, &mut figure);
    }
    colours.legends(plot, shapes, &tracks, &mut figure);
    Ok(figure)
}

/// Returns Zink's theme of the plot's style at a notebook's size, its palette the plot's.
fn theme(plot: &Plot) -> Themed {
    let style = match plot.theme {
        Theme::Ticks => Style::Ticks,
        Theme::White => Style::White,
        Theme::WhiteGrid => Style::WhiteGrid,
        Theme::Dark => Style::Dark,
        Theme::DarkGrid => Style::DarkGrid,
    };
    Themed::seaborn(style, Context::Notebook).palette(colours::palette(plot.palette))
}
