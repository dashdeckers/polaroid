//! Each layer drawn into its panels: a mark for each hue and series, at the layer's items.

use polaroid_core::Refusal;
use rustd3_core::color::Rgb;
use rustd3_core::scale::AnyContinuous;
use rustd3_figure::mark::{dots, line, rect, rule_x, rule_y};
use rustd3_figure::scale::ScaleRef;
use rustd3_figure::{Figure, Panel};

use super::Row;
use super::cells::cells;
use super::colours::Colours;
use super::groups::{Group, groups};
use super::items::{Items, items};
use super::look::{fixed, ruled};
use super::panels::Panels;
use crate::shapes::{Channels, Shapes};
use crate::spec::{Layer, Plot};

/// The x and y scales of a panel.
pub(super) type Scales = (ScaleRef<AnyContinuous>, ScaleRef<AnyContinuous>);

/// The row, shapes, colours, scales and panels that every layer of one figure is drawn with.
pub(super) struct Scene<'r> {
    pub plot: &'r Plot,
    pub shapes: &'r Shapes,
    pub row: &'r Row,
    pub colours: &'r Colours,
    pub scales: Scales,
    pub panels: &'r Panels<'r>,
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
        .hue
        .as_ref()
        .map(|shape| shape.name.as_str());
    let fixed = fixed(scene.plot, layer);
    for group in groups(layer, &items, scene.panels) {
        for (r, c) in scene
            .panels
            .cells(group.place)
        {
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
    let paths = group
        .paths
        .iter()
        .copied()
        .map(Some)
        .collect();
    let tip = items.tip(paths);
    let points = || -> Vec<(f64, f64)> {
        group
            .paths
            .iter()
            .map(|path| (items.number("x", path), items.number("y", path)))
            .collect()
    };
    match layer {
        Layer::Line(spec) => {
            let mut mark = line(points(), x, y).dash(spec.dash.clone());
            mark = match (keys, group.key.clone(), fixed) {
                (Some(keys), Some(key), _) => mark.stroke(keys, key),
                (_, _, Some(colour)) => mark.color(colour),
                _ => mark,
            };
            if let Some(linewidth) = spec.linewidth {
                mark = mark.width(linewidth);
            }
            if let Some(tip) = tip {
                mark = mark.tip(tip);
            }
            panel.mark(mark);
        }
        Layer::Dots(spec) => {
            let mut mark = dots(points(), x, y);
            mark = match (keys, group.key.clone(), fixed) {
                (Some(keys), Some(key), _) => mark.fill(keys, key),
                (_, _, Some(colour)) => mark.color(colour),
                _ => mark,
            };
            if let Some(opacity) = spec.opacity {
                mark = mark.opacity(opacity);
            }
            if let Some(tip) = tip {
                mark = mark.tip(tip);
            }
            panel.mark(mark);
        }
        Layer::Rect(_) => {
            let rows: Vec<([f64; 2], [f64; 2])> = group
                .paths
                .iter()
                .map(|path| {
                    let ends = |a, b| {
                        [
                            items.number(a, path),
                            items.number(b, path),
                        ]
                    };
                    (ends("x", "x2"), ends("y", "y2"))
                })
                .collect();
            let mut mark = rect(rows, x, y);
            mark = match (keys, group.key.clone(), fixed) {
                (Some(keys), Some(key), _) => mark.fill(keys, key),
                (_, _, Some(colour)) => mark.fill_color(colour),
                _ => mark,
            };
            if let Some(tip) = tip {
                mark = mark.tip(tip);
            }
            panel.mark(mark);
        }
        Layer::RuleX(spec) => {
            for path in &group.paths {
                let rule = rule_x(items.number("x", path), x).dash(spec.dash.clone());
                panel.mark(ruled(rule, fixed, spec.linewidth));
            }
        }
        Layer::RuleY(spec) => {
            for path in &group.paths {
                let rule = rule_y(items.number("y", path), y).dash(spec.dash.clone());
                panel.mark(ruled(rule, fixed, spec.linewidth));
            }
        }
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
