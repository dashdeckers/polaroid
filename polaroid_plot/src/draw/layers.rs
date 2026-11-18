//! Each layer drawn into its panel: a mark for each colour and series, at the items of the layer.

use polaroid_core::Refusal;
use rustd3_core::color::Rgb;
use rustd3_core::scale::AnyContinuous;
use rustd3_figure::Panel;
use rustd3_figure::mark::{Rule, dots, line, rect, rule_x, rule_y};
use rustd3_figure::scale::ScaleRef;

use super::Row;
use super::colours::{Colours, palette};
use super::items::{groups, items};
use crate::spec::{Layer, Plot};

/// The x and y scales of a panel.
type Scales = (ScaleRef<AnyContinuous>, ScaleRef<AnyContinuous>);

/// Draws `layer`, at `at` in the args, of `row` into `panel` on `scales`.
pub(super) fn layer(
    plot: &Plot,
    layer: &Layer,
    at: &str,
    row: &Row,
    colours: &Colours,
    (x, y): Scales,
    panel: &mut Panel<'static>,
) -> Result<(), Refusal> {
    let Some(items) = items(layer, at, row)? else {
        return Ok(());
    };
    let keys = layer
        .colour()
        .and(row.get(&format!("{at}/colour")))
        .and_then(|(shape, _)| colours.get(&shape.name));
    let tips = layer.tip().len();
    let fixed = fixed(plot, layer);
    for group in groups(layer, &items) {
        let point = |path: &[usize; 2]| (items.number("x", path), items.number("y", path));
        let tip = items.tip(tips, group.paths.clone());
        match layer {
            Layer::Line(spec) => {
                let points: Vec<(f64, f64)> = group
                    .paths
                    .iter()
                    .map(point)
                    .collect();
                let mut mark = line(points, x, y).dash(spec.dash.clone());
                mark = match (keys, group.key, fixed) {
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
                mark = match (keys, group.key, fixed) {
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
                mark = match (keys, group.key, fixed) {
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
