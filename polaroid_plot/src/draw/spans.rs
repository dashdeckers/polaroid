//! The marks with two ends: rects, the spans of a rect over the whole plot, and rules.

use polaroid_core::Refusal;
use zink_d3::color::Rgb;
use zink_d3::scale::AnyContinuous;
use zink_figure::Panel;
use zink_figure::mark::{Rule, rect, rule_x, rule_y, span_x, span_y};
use zink_figure::scale::{Position, ScaleRef};

use super::colours::Hues;
use super::groups::Group;
use super::items::Items;
use super::layers::Scales;
use crate::spec::{Field, Layer};

/// The colour of one mark: of its hue, the layer's own, or the theme's.
#[derive(Clone)]
pub(super) enum Fill {
    Hue(Hues, String),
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
    let ends = |fields| -> Vec<[f64; 2]> {
        group
            .paths
            .iter()
            .map(|path| ends(items, fields, path))
            .collect()
    };
    let opacity = layer
        .opacity
        .unwrap_or(1.0);
    if layer.x.is_none() || layer.y.is_none() {
        let mark = match layer.x {
            Some(_) => span_x(ends([Field::X, Field::X2]), x.numbers_scale(items)?),
            None => span_y(ends([Field::Y, Field::Y2]), y),
        };
        panel.mark(
            match fill {
                Fill::Hue(hues, text) => mark.fill(hues, text),
                Fill::Fixed(colour) => mark.fill_color(colour),
                Fill::Theme => mark,
            }
            .opacity(opacity),
        );
        return Ok(());
    }
    let x = x.numbers_scale(items)?;
    let rows = ends([Field::X, Field::X2])
        .into_iter()
        .zip(ends([Field::Y, Field::Y2]))
        .collect::<Vec<_>>();
    let mut mark = match fill {
        Fill::Hue(hues, text) => rect(rows, x, y).fill(hues, text),
        Fill::Fixed(colour) => rect(rows, x, y).fill_color(colour),
        Fill::Theme => rect(rows, x, y),
    }
    .opacity(opacity);
    if let Some(tip) = items.tip(&group.paths) {
        mark = mark.tip(tip);
    }
    panel.mark(mark);
    Ok(())
}

/// Draws a rule at the `x` of each item of `group`, from `y` to `y2` where the layer has them.
pub(super) fn rules_x(
    layer: &Layer,
    items: &Items,
    group: &Group,
    (x, y): Scales,
    colour: Option<Rgb>,
    panel: &mut Panel<'static>,
) -> Result<(), Refusal> {
    for path in &group.paths {
        let span = layer
            .y
            .as_ref()
            .map(|_| (y, ends(items, [Field::Y, Field::Y2], path)));
        match x.names_scale(items)? {
            Some(names) => {
                if let Some(name) = items.name(Field::X, path) {
                    panel.mark(styled(rule_x(name, names), span, layer, colour));
                }
            }
            None => {
                let rule = rule_x(items.number(Field::X, path), x.numbers_scale(items)?);
                panel.mark(styled(rule, span, layer, colour));
            }
        }
    }
    Ok(())
}

/// Draws a rule at the `y` of each item of `group`, from `x` to `x2` where the layer has them.
pub(super) fn rules_y(
    layer: &Layer,
    items: &Items,
    group: &Group,
    (x, y): Scales,
    colour: Option<Rgb>,
    panel: &mut Panel<'static>,
) -> Result<(), Refusal> {
    for path in &group.paths {
        let span = match layer.x {
            Some(_) => Some((
                x.numbers_scale(items)?,
                ends(items, [Field::X, Field::X2], path),
            )),
            None => None,
        };
        let rule = rule_y(items.number(Field::Y, path), y);
        panel.mark(styled(rule, span, layer, colour));
    }
    Ok(())
}

/// Returns the numbers of the two channels `fields` of the item at `path`.
fn ends(
    items: &Items,
    fields: [Field; 2],
    path: &[usize; 2],
) -> [f64; 2] {
    fields.map(|field| items.number(field, path))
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
