//! One figure of rustd3 drawn from one row of the gathered frame.

mod bars;
mod cells;
mod colours;
mod dots;
mod facets;
mod groups;
mod items;
mod layers;
mod names;
mod ramp;
mod row;
mod segments;
mod spans;
mod tracks;

use std::collections::BTreeMap;
use std::rc::Rc;

use polaroid_core::{Refusal, caught};
use polars::prelude::{DataFrame, IntoLazy, PolarsResult, Schema};
use rustd3_core::format;
use rustd3_core::scale::{self, AnyContinuous};
use rustd3_figure::scale::{Fit as Fitted, ScaleRef};
use rustd3_figure::theme::{Context, Style};
use rustd3_figure::{Figure, Theme as Themed, axis};

use self::colours::Colours;
use self::facets::Facets;
use self::layers::Scene;
use self::names::X;
pub(crate) use self::row::Row;
use self::tracks::Tracks;
use crate::image::image;
use crate::shapes::{Channels, Shapes, kept, shapes};
use crate::spec::{Axis, Fit, Limit, Plot, Scale, Theme, key};
use crate::valid::{valid, valid_limits};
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

/// Returns the picture of `row` of `rows` over `columns` as the block draws it, a panic refused.
pub fn picture(
    plot: &Plot,
    columns: &Schema,
    rows: &DataFrame,
    row: usize,
) -> Result<Vec<u8>, Refusal> {
    if row >= rows.height() {
        return Err(Refusal::of(format!(
            "there is no row {row} of {}",
            rows.height()
        )));
    }
    guarded(|| {
        let (shapes, keys) = prepared(plot, columns, rows)?;
        let read = Row::read(&shapes, |name| rows.column(name), row, keys)?;
        drawn(plot, &shapes, &read)
    })
}

/// Returns the shapes of `plot` over `columns` and its keys over every row, its args judged first.
fn prepared(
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

/// Returns the image of the figure of `row`, a panic while drawing refused with its text.
pub(crate) fn pictured(
    plot: &Plot,
    shapes: &Shapes,
    row: &Row,
) -> Result<Vec<u8>, Refusal> {
    guarded(|| drawn(plot, shapes, row))
}

/// Returns the image of the figure of `row`.
fn drawn(
    plot: &Plot,
    shapes: &Shapes,
    row: &Row,
) -> Result<Vec<u8>, Refusal> {
    figure(plot, shapes, row).and_then(|figure| image(plot, &figure))
}

/// Returns what `work` gives, a panic in it refused with its text.
fn guarded(work: impl FnOnce() -> Result<Vec<u8>, Refusal>) -> Result<Vec<u8>, Refusal> {
    caught(work)
        .map_err(|panic| Refusal::of(format!("a panic while drawing: {}", panic.why)))
        .and_then(|drawn| drawn)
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
        .facets
        .iter()
        .zip(plot.grid())
        .map(|(split, (_, _, panel))| Facets::new(split, panel.col_wrap, row))
        .collect();
    let tracks = Tracks::new(plot, &all)?;
    figure.layout(tracks.grid(plot));
    let names = names::names(plot, shapes, (row, &all), ("x", false))?;
    let ranks = [
        names::names(plot, shapes, (row, &all), ("x", true))?,
        names::names(plot, shapes, (row, &all), ("y", true))?,
    ];
    let (mut xs, mut ys) = (BTreeMap::new(), BTreeMap::new());
    for ((place, cell, panel), facets) in plot
        .grid()
        .into_iter()
        .zip(&all)
    {
        let shared = facets.counts() != [None, None];
        facets.titles(&tracks, &mut figure);
        if let Some(title) = shapes
            .ones
            .get(&format!("{place}/title"))
            .and_then(|title| row.value(title))
        {
            figure
                .panel_at(tracks.cell(cell, (0, 0)))
                .title(title.text());
        }
        let mut scales = Vec::new();
        let x_limits = limits(
            &panel.x_axis,
            &format!("{place}/x_axis/limits"),
            shapes,
            row,
        );
        let y_limits = limits(
            &panel.y_axis,
            &format!("{place}/y_axis/limits"),
            shapes,
            row,
        );
        for at in facets.cells([None, None]) {
            let kx = (key(plot.sharex, false, cell), key(panel.sharex, true, at));
            let ky = (key(plot.sharey, false, cell), key(panel.sharey, true, at));
            let ranked = [
                ranks[0].get(&kx),
                ranks[1].get(&ky),
            ]
            .map(|names| names.map(|names| Rc::from(names.as_slice())));
            let named = names
                .get(&kx)
                .cloned();
            if named.is_some() && ranked[0].is_some() {
                let why = "cells stand names at their ranks, other marks at even places: give the \
                           cells an x of their own";
                return Err(Refusal::at(&format!("{place}/x_axis"), why));
            }
            let x = *xs
                .entry(kx)
                .or_insert_with(|| match named {
                    Some(named) => names::scale(named, &mut figure),
                    None => X::Numbers(fitted(&panel.x_axis, x_limits, &mut figure)),
                });
            let y = *ys
                .entry(ky)
                .or_insert_with(|| fitted(&panel.y_axis, y_limits, &mut figure));
            scales.push((at, tracks.cell(cell, at), (x, y), ranked));
        }
        let own: Vec<&Channels> = shapes
            .layers
            .iter()
            .filter(|channels| channels.cell == cell)
            .collect();
        let scene = Scene {
            row,
            colours: &colours,
            scales: &scales,
            facets,
        };
        for (layer, channels) in panel
            .layers
            .iter()
            .zip(&own)
        {
            layers::layer(&scene, layer, channels, &mut figure)?;
        }
        let label = |axis: &Axis, name: &str| {
            axis.label
                .clone()
                .or_else(|| items::first(&panel.layers, &own, name))
                .unwrap_or_default()
        };
        let (x_label, y_label) = (label(&panel.x_axis, "x"), label(&panel.y_axis, "y"));
        let written = |axis: &Axis| !shared && axis.label.is_some();
        for (_, drawn, (x, y), [x_ranks, y_ranks]) in &scales {
            let drawn = figure.panel_at(drawn.clone());
            match (x, x_ranks) {
                (X::Numbers(x), Some(ranks)) => drawn.axis(
                    names::ranked(axis::bottom(*x), Rc::clone(ranks))
                        .share_label(shared)
                        .keep_label(written(&panel.x_axis))
                        .label(x_label.clone()),
                ),
                (X::Numbers(x), None) => drawn
                    .axis(numbers(&panel.x_axis, axis::bottom(*x), shared).label(x_label.clone())),
                (X::Names(x), _) => drawn.axis(
                    names::axis(*x)
                        .share_label(shared)
                        .keep_label(written(&panel.x_axis))
                        .label(x_label.clone()),
                ),
            };
            match y_ranks {
                Some(ranks) => drawn.axis(
                    names::ranked(axis::left(*y), Rc::clone(ranks))
                        .share_label(shared)
                        .keep_label(written(&panel.y_axis))
                        .label(y_label.clone()),
                ),
                None => drawn
                    .axis(numbers(&panel.y_axis, axis::left(*y), shared).label(y_label.clone())),
            };
        }
    }
    colours.legends(plot, shapes, &tracks, &mut figure);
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

/// Returns the limits of `axis` at `at` in `row`, each a number or read; none, so it fits, where a
/// read end is null or the ends do not rise.
fn limits(
    axis: &Axis,
    at: &str,
    shapes: &Shapes,
    row: &Row,
) -> Option<[f64; 2]> {
    let limits = axis
        .limits
        .as_ref()?;
    let mut ends = [f64::NAN; 2];
    for (i, (end, limit)) in ends
        .iter_mut()
        .zip(limits)
        .enumerate()
    {
        *end = match limit {
            Limit::Number(number) => *number,
            Limit::Expr(_) => shapes
                .ones
                .get(&format!("{at}/{i}"))
                .and_then(|shape| row.value(shape))
                .map_or(f64::NAN, |value| value.number()),
        };
    }
    valid_limits(ends, axis.scale, at).ok()?;
    Some(ends)
}

/// Returns the scale of `axis` over `limits` in `figure`, or fitted as the axis says.
fn fitted(
    axis: &Axis,
    limits: Option<[f64; 2]>,
    figure: &mut Figure<'static>,
) -> ScaleRef<AnyContinuous> {
    let kind: AnyContinuous = match axis.scale {
        Scale::Linear => scale::linear().into(),
        Scale::Log => scale::log().into(),
        Scale::Symlog => scale::symlog().into(),
        Scale::Sqrt => scale::sqrt().into(),
    };
    match (limits, axis.fit) {
        (Some(limits), _) => figure.scale(kind.domain(limits)),
        (None, Fit::All) => figure.fit(kind),
        (None, Fit::Visible) => figure.fit_with(kind, Fitted::Visible),
        (None, Fit::Robust) => figure.fit_with(kind, Fitted::Middle(0.96)),
    }
}

/// Returns `drawn` ticked in the format of `axis`; one title a side if `shared`, else written ones.
fn numbers(
    axis: &Axis,
    drawn: axis::Axis<'static, AnyContinuous>,
    shared: bool,
) -> axis::Axis<'static, AnyContinuous> {
    let drawn = drawn
        .minor(true)
        .share_label(shared)
        .keep_label(!shared && axis.label.is_some());
    match axis
        .format
        .as_deref()
        .map(format::format)
    {
        Some(Ok(written)) => drawn.format(move |number| written.format(*number)),
        _ => drawn,
    }
}
