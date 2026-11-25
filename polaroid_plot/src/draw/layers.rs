//! Each layer drawn into its facets: a mark for each hue and series, at the layer's items.

use polaroid_core::Refusal;
use rustd3_core::color::Rgb;
use rustd3_core::scale::AnyContinuous;
use rustd3_figure::layout::Cell;
use rustd3_figure::mark::{dots, line};
use rustd3_figure::scale::ScaleRef;
use rustd3_figure::{Figure, Panel};

use super::Row;
use super::cells::cells;
use super::colours::Colours;
use super::facets::Facets;
use super::groups::{Group, groups};
use super::items::{Items, items};
use super::spans::{Fill, rects, rules};
use crate::shapes::Channels;
use crate::spec::{Layer, Mark};
use crate::valid::colour_of;

/// The x and y scales of a panel.
pub(super) type Scales = (ScaleRef<AnyContinuous>, ScaleRef<AnyContinuous>);

/// The row, colours, facets and each facet's cell and scales that a panel's layers are drawn with.
pub(super) struct Scene<'r> {
    pub row: &'r Row,
    pub colours: &'r Colours,
    pub scales: &'r [((usize, usize), Cell, Scales)],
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
        for (_, cell, scales) in scene
            .scales
            .iter()
            .filter(|(at, ..)| cells.contains(at))
        {
            let panel = figure.panel_at(cell.clone());
            marks(scene, layer, &items, &group, (name, fixed, *scales), panel)?;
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
    (name, fixed, scales): (Option<&str>, Option<Rgb>, Scales),
    panel: &mut Panel<'static>,
) -> Result<(), Refusal> {
    let (x, y) = scales;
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
    let fill = match (keys, group.key.clone(), fixed) {
        (Some(keys), Some(key), _) => Fill::Keyed(keys, key),
        (_, _, Some(colour)) => Fill::Fixed(colour),
        _ => Fill::Theme,
    };
    let paths = group
        .paths
        .iter()
        .copied()
        .map(Some)
        .collect();
    let tip = items.tip(paths);
    let points: Vec<(f64, f64)> = group
        .paths
        .iter()
        .map(|path| (items.number("x", path), items.number("y", path)))
        .collect();
    match layer.mark {
        Mark::Line => {
            let mut mark = match fill {
                Fill::Keyed(keys, key) => line(points, x, y).stroke(keys, key),
                Fill::Fixed(colour) => line(points, x, y).color(colour),
                Fill::Theme => line(points, x, y),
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
            if let Some(tip) = tip {
                mark = mark.tip(tip);
            }
            panel.mark(mark);
        }
        Mark::Dots => {
            let mut mark = match fill {
                Fill::Keyed(keys, key) => dots(points, x, y).fill(keys, key),
                Fill::Fixed(colour) => dots(points, x, y).color(colour),
                Fill::Theme => dots(points, x, y),
            };
            if let Some(opacity) = layer.opacity {
                mark = mark.opacity(opacity);
            }
            if let Some(tip) = tip {
                mark = mark.tip(tip);
            }
            panel.mark(mark);
        }
        Mark::Rect => rects(layer, items, group, scales, fill, panel),
        Mark::RuleX | Mark::RuleY => rules(layer, items, group, scales, fixed, panel),
        Mark::Cells => {
            let ramp = name.and_then(|name| {
                scene
                    .colours
                    .ramp(name, scene.facets.split.1)
            });
            if let Some(ramp) = ramp {
                cells(items, &group.paths, ramp, scales, panel)?;
            }
        }
    }
    Ok(())
}
