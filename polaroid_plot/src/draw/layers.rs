//! Each layer drawn into its panels: a mark for each colour and series, at the layer's items.

use polaroid_core::Refusal;
use rustd3_core::color::Rgb;
use rustd3_core::scale::AnyContinuous;
use rustd3_figure::mark::{Rule, dots, image, line, rect, rule_x, rule_y};
use rustd3_figure::scale::ScaleRef;
use rustd3_figure::{Figure, Panel};

use super::Row;
use super::cells::grid;
use super::colours::{Colours, palette};
use super::items::{Group, Items, groups, items};
use super::panels::Panels;
use crate::spec::{Layer, Plot};

/// The x and y scales of a panel.
type Scales = (ScaleRef<AnyContinuous>, ScaleRef<AnyContinuous>);

/// The row, colours, scales and panels that every layer of one figure is drawn with.
pub(super) struct Scene<'r> {
    pub plot: &'r Plot,
    pub row: &'r Row,
    pub colours: &'r Colours,
    pub scales: Scales,
    pub panels: &'r Panels<'r>,
}

/// Draws `layer`, at `at` in the args, into the panels of `figure` it falls in.
pub(super) fn layer(
    scene: &Scene,
    layer: &Layer,
    at: &str,
    figure: &mut Figure<'static>,
) -> Result<(), Refusal> {
    let Some(items) = items(layer, at, scene.row)? else {
        return Ok(());
    };
    let name = layer
        .colour()
        .and(
            scene
                .row
                .get(&format!("{at}/colour")),
        )
        .map(|(shape, _)| shape.name.as_str());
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

/// Draws the marks of `group` of `layer` into `panel`, in the colour of `name` or the fixed one.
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
    let tip = items.tip(layer.tip().len(), paths);
    let point = |path: &[usize; 2]| (items.number("x", path), items.number("y", path));
    match layer {
        Layer::Line(spec) => {
            let points: Vec<(f64, f64)> = group
                .paths
                .iter()
                .map(point)
                .collect();
            let mut mark = line(points, x, y).dash(spec.dash.clone());
            mark = match (keys, group.key.clone(), fixed) {
                (Some(keys), Some(key), _) => mark.stroke(keys, key),
                (_, _, Some(hue)) => mark.color(hue),
                _ => mark,
            };
            if let Some(width) = spec.width {
                mark = mark.width(width);
            }
            if let Some(tip) = tip {
                mark = mark.tip(tip);
            }
            panel.mark(mark);
        }
        Layer::Dots(spec) => {
            let points: Vec<(f64, f64)> = group
                .paths
                .iter()
                .map(point)
                .collect();
            let mut mark = dots(points, x, y);
            mark = match (keys, group.key.clone(), fixed) {
                (Some(keys), Some(key), _) => mark.fill(keys, key),
                (_, _, Some(hue)) => mark.color(hue),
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
                (_, _, Some(hue)) => mark.fill_color(hue),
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
                panel.mark(ruled(rule, fixed, spec.width));
            }
        }
        Layer::RuleY(spec) => {
            for path in &group.paths {
                let rule = rule_y(items.number("y", path), y).dash(spec.dash.clone());
                panel.mark(ruled(rule, fixed, spec.width));
            }
        }
        Layer::Cells(_) => {
            let ramp = name.and_then(|name| {
                scene
                    .colours
                    .ramp(name)
            });
            if let (Some(ramp), Some((grid, places))) = (ramp, grid(items, &group.paths)?) {
                let mut mark = image(grid, x, y, ramp);
                if let Some(tip) = items.tip(layer.tip().len(), places) {
                    mark = mark.tip(tip);
                }
                panel.mark(mark);
            }
        }
    }
    Ok(())
}

/// Returns the layer's own colour: its hue, or the palette's first if only translucent.
fn fixed(
    plot: &Plot,
    layer: &Layer,
) -> Option<Rgb> {
    let opacity = match layer {
        Layer::Dots(_) => None,
        _ => layer.opacity(),
    };
    let hue = layer
        .hue()
        .and_then(|hue| {
            hue.parse::<Rgb>()
                .ok()
        })
        .or_else(|| {
            opacity.and_then(|_| {
                palette(plot.palette)
                    .first()
                    .copied()
            })
        })?;
    Some(hue.with_opacity(opacity.unwrap_or(hue.opacity)))
}

/// Returns `rule` in the layer's colour and width, where it has them.
fn ruled(
    rule: Rule<AnyContinuous>,
    hue: Option<Rgb>,
    width: Option<f64>,
) -> Rule<AnyContinuous> {
    let rule = match hue {
        Some(hue) => rule.color(hue),
        None => rule,
    };
    match width {
        Some(width) => rule.width(width),
        None => rule,
    }
}
