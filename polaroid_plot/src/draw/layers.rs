//! Each layer drawn into its panels: a mark for each hue and series, at the layer's items.

use polaroid_core::Refusal;
use rustd3_core::color::Rgb;
use rustd3_core::scale::AnyContinuous;
use rustd3_figure::mark::{dots, line};
use rustd3_figure::scale::ScaleRef;
use rustd3_figure::{Figure, Panel};

use super::Row;
use super::cells::cells;
use super::colours::Colours;
use super::groups::{Group, groups};
use super::items::{Items, items};
use super::panels::Panels;
use super::spans::{Fill, rects, rules};
use crate::shapes::{Channels, Shapes};
use crate::spec::Layer;
use crate::valid::colour_of;

/// The x and y scales of a panel.
pub(super) type Scales = (ScaleRef<AnyContinuous>, ScaleRef<AnyContinuous>);

/// The shapes, row, colours, scales, facets and cell that the layers of one panel are drawn with.
pub(super) struct Scene<'r> {
    pub shapes: &'r Shapes,
    pub row: &'r Row,
    pub colours: &'r Colours,
    pub scales: Scales,
    pub panels: &'r Panels<'r>,
    pub cell: (usize, usize),
}

impl Scene<'_> {
    /// Returns the cells of an item at `place` among the facets, moved to the panel's cell.
    pub(super) fn cells(
        &self,
        place: [Option<usize>; 2],
    ) -> Vec<(usize, usize)> {
        let (row, column) = self.cell;
        self.panels
            .cells(place)
            .into_iter()
            .map(|(r, c)| (row + r, column + c))
            .collect()
    }
}

/// Draws `layer` of `channels` into the panels of `figure` it falls in.
pub(super) fn layer(
    scene: &Scene,
    layer: &Layer,
    channels: &Channels,
    figure: &mut Figure<'static>,
) -> Result<(), Refusal> {
    let Some(items) = items(scene.shapes, channels, scene.row)? else {
        return Ok(());
    };
    let name = channels
        .named
        .get("hue")
        .map(|shape| shape.name.as_str());
    let fixed = layer
        .colour()
        .and_then(|colour| colour_of(colour).ok());
    for group in groups(layer, &items, scene.panels) {
        for (r, c) in scene.cells(group.place) {
            let panel = figure.panel(r, c);
            marks(scene, layer, &items, &group, (name, fixed), panel)?;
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
    (name, fixed): (Option<&str>, Option<Rgb>),
    panel: &mut Panel<'static>,
) -> Result<(), Refusal> {
    let (x, y) = scene.scales;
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
    match layer {
        Layer::Line(spec) => {
            let mut mark = match fill {
                Fill::Keyed(keys, key) => line(points, x, y).stroke(keys, key),
                Fill::Fixed(colour) => line(points, x, y).color(colour),
                Fill::Theme => line(points, x, y),
            }
            .dash(spec.dash.clone())
            .opacity(
                spec.opacity
                    .unwrap_or(1.0),
            );
            if let Some(linewidth) = spec.linewidth {
                mark = mark.width(linewidth);
            }
            if let Some(tip) = tip {
                mark = mark.tip(tip);
            }
            panel.mark(mark);
        }
        Layer::Dots(spec) => {
            let mut mark = match fill {
                Fill::Keyed(keys, key) => dots(points, x, y).fill(keys, key),
                Fill::Fixed(colour) => dots(points, x, y).color(colour),
                Fill::Theme => dots(points, x, y),
            };
            if let Some(opacity) = spec.opacity {
                mark = mark.opacity(opacity);
            }
            if let Some(tip) = tip {
                mark = mark.tip(tip);
            }
            panel.mark(mark);
        }
        Layer::Rect(spec) => rects(spec, items, group, scene.scales, fill, panel),
        Layer::RuleX(_) | Layer::RuleY(_) => rules(layer, items, group, scene.scales, fixed, panel),
        Layer::Cells(_) => {
            let ramp = name.and_then(|name| {
                scene
                    .colours
                    .ramp(name)
            });
            if let Some(ramp) = ramp {
                cells(items, &group.paths, ramp, scene.scales, panel)?;
            }
        }
    }
    Ok(())
}
