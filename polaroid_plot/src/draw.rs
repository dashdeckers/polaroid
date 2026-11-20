//! One figure of rustd3 drawn from one row of the gathered frame.

mod cells;
mod colours;
mod groups;
mod items;
mod layers;
mod panels;
mod ramp;
mod row;
mod spans;

use std::collections::BTreeMap;

use polaroid_core::Refusal;
use polars::prelude::{DataFrame, IntoLazy, PolarsResult, Schema};
use rustd3_core::format;
use rustd3_core::scale::{self, AnyContinuous};
use rustd3_figure::layout::Grid;
use rustd3_figure::scale::{Fit as Fitted, ScaleRef};
use rustd3_figure::theme::{Context, Style};
use rustd3_figure::{Figure, Theme as Themed, axis};

use self::colours::Colours;
use self::layers::{Scales, Scene};
use self::panels::Panels;
pub(crate) use self::row::Row;
use crate::shapes::{Channels, Shapes, kept, shapes};
use crate::spec::{Axis, Fit, Plot, Scale, Theme};
use crate::value::Value;

/// The room for vertical tick labels, in widths of the digit 0, the same on a screen and in a file.
const ROOM: f64 = 2.0;

/// Returns the figure of each row of `rows`, the plot's output over an input of `columns`.
pub fn draw(
    plot: &Plot,
    columns: &Schema,
    rows: &DataFrame,
) -> Result<Vec<Figure<'static>>, Refusal> {
    let shapes = shapes(plot, columns)?;
    let kept = rows
        .clone()
        .lazy()
        .select(kept(plot, &shapes.keys))
        .collect()?;
    let keys = kept
        .columns()
        .iter()
        .map(|column| Value::of(column, 0))
        .collect::<PolarsResult<Vec<_>>>()?;
    (0..rows.height())
        .map(|row| {
            let read = Row::read(&shapes, |name| rows.column(name), row, keys.clone())?;
            figure(plot, &shapes, &read)
        })
        .collect()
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
    let grid = plot.grid();
    let scales: Vec<Scales> = grid
        .iter()
        .map(|panel| {
            (
                fitted(panel.x_axis, &mut figure),
                fitted(panel.y_axis, &mut figure),
            )
        })
        .collect();
    let colours = Colours::new(plot, shapes, row, &mut figure);
    let panels = Panels::new(shapes, row);
    match plot
        .panels
        .is_empty()
    {
        true => panels.titles(&mut figure),
        false => {
            figure.layout(ratios(plot));
        }
    }
    let mut channels = shapes.layers.iter();
    let mut firsts = BTreeMap::new();
    for (panel, (x, y)) in grid
        .iter()
        .zip(scales)
    {
        let own: Vec<&Channels> = channels
            .by_ref()
            .take(panel.layers.len())
            .collect();
        let scene = Scene {
            shapes,
            row,
            colours: &colours,
            scales: (x, y),
            panels: &panels,
            cell: panel.cell,
        };
        for (layer, channels) in panel
            .layers
            .iter()
            .zip(&own)
        {
            layers::layer(&scene, layer, channels, &mut figure)?;
            if let Some(hue) = channels
                .named
                .get("hue")
            {
                firsts
                    .entry(hue.name.clone())
                    .or_insert(panel.cell);
            }
        }
        let label = |axis: &Axis, name: &str| {
            axis.label
                .clone()
                .or_else(|| items::first(panel.layers, &own, name))
                .unwrap_or_default()
        };
        let (x_label, y_label) = (label(panel.x_axis, "x"), label(panel.y_axis, "y"));
        for cell in scene.cells([None, None]) {
            figure
                .panel(cell.0, cell.1)
                .axis(numbers(panel.x_axis, axis::bottom(x)).label(x_label.clone()))
                .axis(numbers(panel.y_axis, axis::left(y)).label(y_label.clone()));
        }
    }
    colours.legends(plot, &firsts, &mut figure);
    Ok(figure)
}

/// Returns the grid of `panels`, its rows and columns split by the ratios, else evenly.
fn ratios(plot: &Plot) -> Grid {
    let even = |count: usize| vec![1.0; count];
    Grid::new()
        .rows(
            plot.height_ratios
                .clone()
                .unwrap_or_else(|| even(plot.panels.len())),
        )
        .cols(
            plot.width_ratios
                .clone()
                .unwrap_or_else(|| even(plot.widest())),
        )
}

/// Returns rustd3's theme of the plot's style at a notebook's size, its palette the plot's.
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

/// Returns the scale of `axis` in `figure`: over its limits, or fitted as it says.
fn fitted(
    axis: &Axis,
    figure: &mut Figure<'static>,
) -> ScaleRef<AnyContinuous> {
    let kind: AnyContinuous = match axis.scale {
        Scale::Linear => scale::linear().into(),
        Scale::Log => scale::log().into(),
        Scale::Symlog => scale::symlog().into(),
        Scale::Sqrt => scale::sqrt().into(),
    };
    match (axis.limits, axis.fit) {
        (Some(limits), _) => figure.scale(kind.domain(limits)),
        (None, Fit::All) => figure.fit(kind),
        (None, Fit::Visible) => figure.fit_with(kind, Fitted::Visible),
        (None, Fit::Robust) => figure.fit_with(kind, Fitted::Middle(0.96)),
    }
}

/// Returns `drawn` with minor ticks and one label a side, written in the format of `axis`.
fn numbers(
    axis: &Axis,
    drawn: axis::Axis<'static, AnyContinuous>,
) -> axis::Axis<'static, AnyContinuous> {
    let drawn = drawn
        .minor(true)
        .share_label(true);
    match axis
        .format
        .as_deref()
        .map(format::format)
    {
        Some(Ok(written)) => drawn.format(move |number| written.format(*number)),
        _ => drawn,
    }
}
