//! Each layer drawn into its facets: a mark for each hue and series, at the layer's items.

use polaroid_core::Refusal;
use rustd3_core::color::Rgb;
use rustd3_core::scale::AnyContinuous;
use rustd3_figure::layout::Cell;
use rustd3_figure::mark::line;
use rustd3_figure::scale::ScaleRef;
use rustd3_figure::{Figure, Panel};

use super::Row;
use super::bars::bars;
use super::cells::cells;
use super::colours::Colours;
use super::dots::{Dotted, dotted};
use super::facets::Facets;
use super::groups::{Group, groups};
use super::items::{Items, items};
use super::names::{Ranks, X};
use super::segments::segments;
use super::spans::{Fill, rects, rules};
use crate::shapes::Channels;
use crate::spec::{Layer, Mark};
use crate::valid::colour_of;

/// The x and y scales of a panel.
pub(super) type Scales = (X, ScaleRef<AnyContinuous>);

/// The x and y scales of a panel of numbers on both axes.
pub(super) type Numbers = (ScaleRef<AnyContinuous>, ScaleRef<AnyContinuous>);

/// The row, colours, facets and each facet's cell and scales that a panel's layers are drawn with.
pub(super) struct Scene<'r> {
    pub row: &'r Row,
    pub colours: &'r Colours,
    pub scales: &'r [((usize, usize), Cell, Scales, Ranks)],
    pub facets: &'r Facets<'r>,
}

/// Draws `layer` of `channels` into the facets of its panel it falls in.
pub(super) fn layer(
    scene: &Scene,
    layer: &Layer,
    channels: &Channels,
    figure: &mut Figure<'static>,
) -> Result<(), Refusal> {
    let Some(items) = items(scene.facets.split, channels, scene.row)? else {
        return Ok(());
    };
    let name = channels
        .named
        .get("hue")
        .map(|shape| shape.name.as_str());
    let fixed = layer
        .colour
        .as_deref()
        .and_then(|colour| colour_of(colour).ok());
    for group in groups(layer, &items, scene.facets) {
        let cells = scene
            .facets
            .cells(group.place);
        for (_, cell, scales, ranks) in scene
            .scales
            .iter()
            .filter(|(at, ..)| cells.contains(at))
        {
            let panel = figure.panel_at(cell.clone());
            marks(
                scene,
                layer,
                &items,
                &group,
                (name, fixed, *scales, ranks),
                panel,
            )?;
        }
    }
    Ok(())
}

/// Draws the marks of `group` of `layer` into `panel`, in the colours of `name` or the fixed one.
fn marks(
    scene: &Scene,
    layer: &Layer,
    items: &Items,
    group: &Group,
    (name, fixed, scales, ranks): (Option<&str>, Option<Rgb>, Scales, &Ranks),
    panel: &mut Panel<'static>,
) -> Result<(), Refusal> {
    let (x, y) = scales;
    if let Some(axis) = ["x", "y"]
        .into_iter()
        .zip(ranks)
        .find(|(axis, ranked)| {
            ranked.is_some()
                && layer.mark != Mark::Cells
                && items
                    .channels
                    .named
                    .contains_key(axis)
        })
        .map(|(axis, _)| axis)
    {
        let why = "cells put names at their ranks on this axis, so a number here would read as a \
                   rank: give the cells an axis of their own";
        return Err(Refusal::at(&items.place(axis), why));
    }
    if !group
        .paths
        .iter()
        .any(|path| items.placed(path))
    {
        return Ok(());
    }
    let keys = name.and_then(|name| {
        scene
            .colours
            .get(name)
    });
    let ramp = name.and_then(|name| {
        scene
            .colours
            .ramp(name, scene.facets.split.1)
    });
    let fill = match (keys, group.key.clone(), fixed) {
        (Some(keys), Some(key), _) => Fill::Keyed(keys, key),
        (_, _, Some(colour)) => Fill::Fixed(colour),
        _ => Fill::Theme,
    };
    match layer.mark {
        Mark::Line => {
            let x = x.numbers(items)?;
            let points: Vec<(f64, f64)> = group
                .paths
                .iter()
                .map(|path| (items.number("x", path), items.number("y", path)))
                .collect();
            let hue = group
                .paths
                .first()
                .map_or(f64::NAN, |path| items.number("hue", path));
            let mut mark = match (ramp, fill) {
                (Some(ramp), _) => line(points, x, y).stroke(ramp, hue),
                (_, Fill::Keyed(keys, key)) => line(points, x, y).stroke(keys, key),
                (_, Fill::Fixed(colour)) => line(points, x, y).color(colour),
                (_, Fill::Theme) => line(points, x, y),
            }
            .dash(layer.dash.clone())
            .opacity(
                layer
                    .opacity
                    .unwrap_or(1.0),
            );
            if let Some(linewidth) = layer.linewidth {
                mark = mark.width(linewidth);
            }
            let paths = group
                .paths
                .iter()
                .copied()
                .map(Some)
                .collect();
            if let Some(tip) = items.tip(paths) {
                mark = mark.tip(tip);
            }
            panel.mark(mark);
        }
        Mark::Dots => {
            let drawn = Dotted {
                scene,
                layer,
                items,
                group,
                ramp,
            };
            dotted(&drawn, fill, scales, panel)?;
        }
        Mark::Rect => rects(layer, items, group, scales, fill, panel)?,
        Mark::Segment => segments(layer, items, group, (fill, ramp), scales, panel)?,
        Mark::RuleX | Mark::RuleY => rules(layer, items, group, scales, fixed, panel)?,
        Mark::Bar => bars(layer, items, group, fill, scales, panel)?,
        Mark::Cells => {
            if let Some(ramp) = ramp {
                cells(
                    items,
                    &group.paths,
                    (ramp, ranks),
                    (x.numbers(items)?, y),
                    panel,
                )?;
            }
        }
    }
    Ok(())
}
