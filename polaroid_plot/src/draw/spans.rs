//! The marks with two ends: rects, the spans of a rect over the whole plot, and rules.

use rustd3_core::color::Rgb;
use rustd3_figure::Panel;
use rustd3_figure::mark::{rect, rule_x, rule_y, span_x, span_y};

use super::colours::Keys;
use super::groups::Group;
use super::items::Items;
use super::layers::Scales;
use crate::spec::{Layer, Rect};

/// The colour of one mark: of its key, the layer's own, or the theme's.
pub(super) enum Fill {
    Keyed(Keys, String),
    Fixed(Rgb),
    Theme,
}

/// Draws the rects of `group`, or its spans where the rect leaves out `x` or `y`.
pub(super) fn rects(
    spec: &Rect,
    items: &Items,
    group: &Group,
    (x, y): Scales,
    fill: Fill,
    panel: &mut Panel<'static>,
) {
    let ends = |a, b| -> Vec<[f64; 2]> {
        group
            .paths
            .iter()
            .map(|path| {
                [
                    items.number(a, path),
                    items.number(b, path),
                ]
            })
            .collect()
    };
    let opacity = spec
        .opacity
        .unwrap_or(1.0);
    if spec.x.is_none() || spec.y.is_none() {
        let mark = match spec.x {
            Some(_) => span_x(ends("x", "x2"), x),
            None => span_y(ends("y", "y2"), y),
        };
        panel.mark(
            match fill {
                Fill::Keyed(keys, key) => mark.fill(keys, key),
                Fill::Fixed(colour) => mark.fill_color(colour),
                Fill::Theme => mark,
            }
            .opacity(opacity),
        );
        return;
    }
    let rows = ends("x", "x2")
        .into_iter()
        .zip(ends("y", "y2"))
        .collect::<Vec<_>>();
    let mut mark = match fill {
        Fill::Keyed(keys, key) => rect(rows, x, y).fill(keys, key),
        Fill::Fixed(colour) => rect(rows, x, y).fill_color(colour),
        Fill::Theme => rect(rows, x, y),
    }
    .opacity(opacity);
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

/// Draws a rule at each item of `group`, from one end to the other where the layer has them.
pub(super) fn rules(
    layer: &Layer,
    items: &Items,
    group: &Group,
    (x, y): Scales,
    colour: Option<Rgb>,
    panel: &mut Panel<'static>,
) {
    for path in &group.paths {
        let ends = |a, b| {
            [
                items.number(a, path),
                items.number(b, path),
            ]
        };
        let (rule, linewidth, dash) = match layer {
            Layer::RuleX(spec) => {
                let rule = rule_x(items.number("x", path), x);
                let rule = match spec.y {
                    Some(_) => rule.span(y, ends("y", "y2")),
                    None => rule,
                };
                (rule, spec.linewidth, &spec.dash)
            }
            Layer::RuleY(spec) => {
                let rule = rule_y(items.number("y", path), y);
                let rule = match spec.x {
                    Some(_) => rule.span(x, ends("x", "x2")),
                    None => rule,
                };
                (rule, spec.linewidth, &spec.dash)
            }
            _ => return,
        };
        let mut rule = rule.dash(dash.clone());
        if let Some(colour) = colour {
            rule = rule.color(colour);
        }
        if let Some(linewidth) = linewidth {
            rule = rule.width(linewidth);
        }
        panel.mark(rule);
    }
}
