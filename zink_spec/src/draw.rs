//! One figure of Zink drawn from one row of the gathered frame.

mod axes;
mod bars;
mod cells;
mod colours;
mod dots;
mod facets;
mod groups;
mod hover;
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
mod view;

use polars::prelude::{DataFrame, IntoLazy, PolarsResult, Schema};
use zink_d3::scale::AnyContinuous;
use zink_figure::scale::ScaleRef;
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
use crate::Error;
use crate::columns::{Channels, Columns, columns, kept};
use crate::spec::{Plot, Theme};
use crate::valid::valid;
use crate::value::Value;

/// A figure, and the scales of numbers on its horizontal and on its vertical axes.
pub(crate) type Drawn = (Figure<'static>, [Vec<ScaleRef<AnyContinuous>>; 2]);

/// The room every labelled vertical axis keeps past its tick labels, in widths of the digit 0,
/// the same on a screen and in a file.
const ROOM: f64 = 2.0;

/// Returns the figure of each row of `rows` over an input of `schema`, `plot` judged first.
pub fn draw(
    plot: &Plot,
    schema: &Schema,
    rows: &DataFrame,
) -> Result<Vec<Figure<'static>>, Error> {
    let (columns, kept) = prepared(plot, schema, rows)?;
    (0..rows.height())
        .map(|row| {
            let read = Row::read(&columns, |name| rows.column(name), row, kept.clone())?;
            figure(plot, &columns, &read).map(|(figure, _)| figure)
        })
        .collect()
}

/// Returns the columns of `plot` over `schema` and what is kept over `rows`, `plot` judged first.
pub(super) fn prepared(
    plot: &Plot,
    schema: &Schema,
    rows: &DataFrame,
) -> Result<(Columns, Vec<Value>), Error> {
    valid(plot)?;
    let plot_columns = columns(plot, schema)?;
    let frame = rows
        .clone()
        .lazy()
        .select(kept(&plot_columns.kept))
        .collect()?;
    let kept = frame
        .columns()
        .iter()
        .map(|column| Value::of(column, 0))
        .collect::<PolarsResult<Vec<_>>>()?;
    Ok((plot_columns, kept))
}

/// Returns the figure of `row`: its scales, panels, layers, axes, title and legends.
pub(crate) fn figure(
    plot: &Plot,
    columns: &Columns,
    row: &Row,
) -> Result<Drawn, Error> {
    let mut figure = Figure::new();
    figure
        .theme(theme(plot))
        .axis_room(ROOM);
    if let Some(title) = columns
        .title
        .as_ref()
        .and_then(|title| row.value(title))
    {
        figure.title(title.text());
    }
    let colours = Colours::new(plot, columns, row, &mut figure);
    let all: Vec<Facets> = columns
        .grid
        .iter()
        .map(|panel| Facets::new(panel, row))
        .collect();
    let tracks = Tracks::new(plot, &all)?;
    figure.layout(tracks.grid(plot));
    let mut scales = FigureScales::new(plot, columns, row, &all)?;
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
                .panel_at(tracks.cell(panel.grid_at, (0, 0)))
                .title(title.text());
        }
        let scaled = scales.scaled(plot, facets, (&tracks, row), &mut figure)?;
        let own: Vec<&Channels> = columns
            .layers
            .iter()
            .filter(|channels| channels.grid_at == panel.grid_at)
            .collect();
        let scene = Scene {
            row,
            colours: &colours,
            scaled: &scaled,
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
        axes(&panel.args, &own, &scaled, faceted, &mut figure);
    }
    colours.legends(plot, columns, &tracks, &mut figure);
    Ok((figure, scales.numbers()))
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
