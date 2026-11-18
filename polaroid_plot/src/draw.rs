//! One figure of rustd3 drawn from one row of the gathered frame.

mod colours;
mod items;
mod layers;

use std::collections::BTreeMap;

use polaroid_core::Refusal;
use polars::prelude::{Column, DataFrame, PlSmallStr, PolarsResult, Schema};
use rustd3_core::format;
use rustd3_core::scale::{self, AnyContinuous};
use rustd3_figure::scale::{Fit as Fitted, ScaleRef};
use rustd3_figure::theme::{Context, Style};
use rustd3_figure::{Figure, Theme as Themed, axis};

use self::colours::Colours;
use crate::shapes::{Shape, Shapes, shapes};
use crate::spec::{Axis, Fit, Plot, Scale, Theme};
use crate::value::Value;

/// The room past vertical tick labels, in widths of "0": the screen's, so a file looks the same.
const ROOM: f64 = 2.0;

/// The values of one figure's channels, read from its row of the gathered frame.
pub(crate) struct Row {
    channels: BTreeMap<String, (Shape, Value)>,
    values: BTreeMap<PlSmallStr, Value>,
}

impl Row {
    /// Reads row `row` of the columns of `shapes`, each found by `column`.
    pub(crate) fn read<'c>(
        shapes: &Shapes,
        column: impl Fn(&str) -> PolarsResult<&'c Column>,
        row: usize,
    ) -> PolarsResult<Row> {
        let mut channels = BTreeMap::new();
        for (at, shape) in &shapes.channels {
            let value = Value::of(column(&shape.name)?, row)?;
            channels.insert(at.clone(), (shape.clone(), value));
        }
        let mut values = BTreeMap::new();
        for (name, _) in &shapes.keys {
            let value = Value::of(column(&values_of(name))?, row)?;
            values.insert(name.clone(), value);
        }
        Ok(Row { channels, values })
    }

    /// Returns the shape and value of the channel at `at`, if the args have one there.
    fn get(
        &self,
        at: &str,
    ) -> Option<&(Shape, Value)> {
        self.channels
            .get(at)
    }
}

/// Returns the name of the column of the values of the key `name` over the whole frame.
pub(crate) fn values_of(name: &str) -> String {
    format!("{name}_values")
}

/// Returns the figure of row `row` of `rows`, the plot's output over an input of `columns`.
pub fn draw(
    plot: &Plot,
    columns: &Schema,
    rows: &DataFrame,
    row: usize,
) -> Result<Figure<'static>, Refusal> {
    let shapes = shapes(plot, columns)?;
    let read = Row::read(&shapes, |name| rows.column(name), row)?;
    figure(plot, &read)
}

/// Returns the figure of `row`: its scales, layers, axes, title and legends.
pub(crate) fn figure(
    plot: &Plot,
    row: &Row,
) -> Result<Figure<'static>, Refusal> {
    let mut figure = Figure::new();
    figure
        .theme(theme(plot))
        .axis_room(ROOM);
    if let Some((_, title)) = row.get("/title") {
        figure.title(title.text());
    }
    let x = fitted(&plot.x_axis, &mut figure);
    let y = fitted(&plot.y_axis, &mut figure);
    let colours = Colours::new(plot, row, &mut figure);
    let panel = figure.panel(0, 0);
    for (i, layer) in plot
        .layers
        .iter()
        .enumerate()
    {
        layers::layer(
            plot,
            layer,
            &format!("/layers/{i}"),
            row,
            &colours,
            (x, y),
            panel,
        )?;
    }
    let label = |axis: &Axis, name: &str| {
        axis.label
            .clone()
            .or_else(|| items::first(plot, row, name))
            .unwrap_or_default()
    };
    panel
        .axis(numbers(&plot.x_axis, axis::bottom(x)).label(label(&plot.x_axis, "x")))
        .axis(numbers(&plot.y_axis, axis::left(y)).label(label(&plot.y_axis, "y")));
    colours.legends(plot.legend, &mut figure);
    Ok(figure)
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
        (None, Fit::Robust) => figure.fit_with(kind, Fitted::Middle(0.98)),
    }
}

/// Returns `drawn` with minor ticks, its ticks written in the format of `axis` if it has one.
fn numbers(
    axis: &Axis,
    drawn: axis::Axis<'static, AnyContinuous>,
) -> axis::Axis<'static, AnyContinuous> {
    let drawn = drawn.minor(true);
    match axis
        .format
        .as_deref()
        .map(format::format)
    {
        Some(Ok(written)) => drawn.format(move |number| written.format(*number)),
        _ => drawn,
    }
}
