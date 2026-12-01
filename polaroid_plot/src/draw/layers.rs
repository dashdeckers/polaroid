//! Each layer drawn into its facets: a mark for each hue and series, at the layer's items.

use polaroid_core::Refusal;
use zink_d3::color::Rgb;
use zink_d3::scale::AnyContinuous;
use zink_figure::scale::ScaleRef;
use zink_figure::{Figure, Panel};

use super::Row;
use super::bars::bars;
use super::cells::cells;
use super::colours::Colours;
use super::dots::{DotGroup, dotted};
use super::facets::Facets;
use super::groups::{Group, groups};
use super::items::{Items, items};
use super::names::{Ranks, X};
use super::scales::Facet;
use super::segments::{lines, segments};
use super::spans::{Fill, rects, rules_x, rules_y};
use crate::columns::Channels;
use crate::spec::{Field, Layer, Mark};
use crate::valid::colour_of;

/// The x and y scales of a panel.
pub(super) type Scales = (X, ScaleRef<AnyContinuous>);

/// The x and y scales of a panel of numbers on both axes.
pub(super) type NumberScales = (ScaleRef<AnyContinuous>, ScaleRef<AnyContinuous>);

/// The row, colours and facets a panel's layers are drawn in, each facet with its scales.
pub(super) struct Scene<'r> {
    pub row: &'r Row,
    pub colours: &'r Colours,
    pub scaled: &'r [Facet],
    pub facets: &'r Facets<'r>,
}

/// Draws `layer` of `channels` into each facet of its panel that its items fall in.
pub(super) fn layer(
    scene: &Scene,
    layer: &Layer,
    channels: &Channels,
    figure: &mut Figure<'static>,
) -> Result<(), Refusal> {
    let Some(items) = items(scene.facets.panel, channels, scene.row)? else {
        return Ok(());
    };
    let name = channels
        .fields
        .get(&Field::Hue)
        .map(|channel| {
            channel
                .name
                .as_str()
        });
    let fixed = layer
        .colour
        .as_deref()
        .and_then(|colour| colour_of(colour).ok());
    for group in groups(layer, &items, scene.facets) {
        let holding = scene
            .facets
            .holding(group.place);
        for (_, cell, scales, ranks) in scene
            .scaled
            .iter()
            .filter(|(facet, ..)| holding.contains(facet))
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
    if let Some(axis) = [Field::X, Field::Y]
        .into_iter()
        .zip(ranks)
        .find(|(axis, ranked)| {
            ranked.is_some()
                && layer.mark != Mark::Cells
                && items
                    .channels
                    .fields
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
    let hues = name.and_then(|name| {
        scene
            .colours
            .get(name)
    });
    let ramp = name.and_then(|name| {
        scene.colours.ramp(
            name,
            scene
                .facets
                .panel
                .grid_at,
        )
    });
    let fill = match (hues, group.hue.clone(), fixed) {
        (Some(hues), Some(text), _) => Fill::Hue(hues, text),
        (_, _, Some(colour)) => Fill::Fixed(colour),
        _ => Fill::Theme,
    };
    match layer.mark {
        Mark::Line => lines(layer, items, group, (fill, ramp), scales, panel)?,
        Mark::Dots => {
            let dots = DotGroup {
                scene,
                layer,
                items,
                group,
                ramp,
            };
            dotted(&dots, fill, scales, panel)?;
        }
        Mark::Rect => rects(layer, items, group, scales, fill, panel)?,
        Mark::Segment => segments(layer, items, group, (fill, ramp), scales, panel)?,
        Mark::RuleX => rules_x(layer, items, group, scales, fixed, panel)?,
        Mark::RuleY => rules_y(layer, items, group, scales, fixed, panel)?,
        Mark::Bar => bars(scene, layer, items, group, fill, scales, panel)?,
        Mark::Cells => {
            if let Some(ramp) = ramp {
                cells(
                    items,
                    &group.paths,
                    (ramp, ranks),
                    (x.numbers_scale(items)?, y),
                    panel,
                )?;
            }
        }
    }
    Ok(())
}
