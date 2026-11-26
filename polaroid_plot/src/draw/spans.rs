//! The marks with two ends: rects, the spans of a rect over the whole plot, and rules.

use polaroid_core::Refusal;
use rustd3_core::color::Rgb;
use rustd3_core::scale::AnyContinuous;
use rustd3_figure::Panel;
use rustd3_figure::mark::{Rule, rect, rule_x, rule_y, span_x, span_y};
use rustd3_figure::scale::{Position, ScaleRef};

use super::colours::Keys;
use super::groups::Group;
use super::items::Items;
use super::layers::Scales;
use super::names::name;
use crate::spec::{Layer, Mark};

/// The colour of one mark: of its key, the layer's own, or the theme's.
#[derive(Clone)]
pub(super) enum Fill {
    Keyed(Keys, String),
    Fixed(Rgb),
    Theme,
}

/// Draws the rects of `group`, or its spans where the rect leaves out `x` or `y`.
pub(super) fn rects(
    layer: &Layer,
    items: &Items,
    group: &Group,
    (x, y): Scales,
    fill: Fill,
    panel: &mut Panel<'static>,
) -> Result<(), Refusal> {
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
    let opacity = layer
        .opacity
        .unwrap_or(1.0);
    if layer.x.is_none() || layer.y.is_none() {
        let mark = match layer.x {
            Some(_) => span_x(ends("x", "x2"), x.numbers(items)?),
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
        return Ok(());
    }
    let x = x.numbers(items)?;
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
    Ok(())
}

/// Draws a rule at each item of `group`, from one end to the other where the layer has them.
pub(super) fn rules(
    layer: &Layer,
    items: &Items,
    group: &Group,
    (x, y): Scales,
    colour: Option<Rgb>,
    panel: &mut Panel<'static>,
) -> Result<(), Refusal> {
    for path in &group.paths {
        let ends = |a, b| {
            [
                items.number(a, path),
                items.number(b, path),
            ]
        };
        match layer.mark {
            Mark::RuleX => {
                let span = layer
                    .y
                    .as_ref()
                    .map(|_| (y, ends("y", "y2")));
                match x.names(items)? {
                    Some(names) => {
                        if let Some(name) = name(items, "x", path) {
                            panel.mark(styled(rule_x(name, names), span, layer, colour));
                        }
                    }
                    None => {
                        let rule = rule_x(items.number("x", path), x.numbers(items)?);
                        panel.mark(styled(rule, span, layer, colour));
                    }
                }
            }
            Mark::RuleY => {
                let span = match layer.x {
                    Some(_) => Some((x.numbers(items)?, ends("x", "x2"))),
                    None => None,
                };
                let rule = rule_y(items.number("y", path), y);
                panel.mark(styled(rule, span, layer, colour));
            }
            _ => return Ok(()),
        }
    }
    Ok(())
}

/// Returns `rule` along its `span`, in the layer's dash, colour, width and opacity.
fn styled<S: Position>(
    rule: Rule<S>,
    span: Option<(ScaleRef<AnyContinuous>, [f64; 2])>,
    layer: &Layer,
    colour: Option<Rgb>,
) -> Rule<S> {
    let rule = match span {
        Some((other, ends)) => rule.span(other, ends),
        None => rule,
    };
    let mut rule = rule.dash(layer.dash.clone());
    if let Some(colour) = colour {
        rule = rule.color(colour);
    }
    if let Some(linewidth) = layer.linewidth {
        rule = rule.width(linewidth);
    }
    if let Some(opacity) = layer.opacity {
        rule = rule.opacity(opacity);
    }
    rule
}
