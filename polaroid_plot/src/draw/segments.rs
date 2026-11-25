//! A mark of segments: a straight line from (`x`, `y`) to (`x2`, `y2`) at each item.

use polaroid_core::Refusal;
use rustd3_figure::Panel;
use rustd3_figure::mark::line;

use super::groups::Group;
use super::items::Items;
use super::layers::Scales;
use super::ramp::Ramped;
use super::spans::Fill;
use crate::spec::Layer;

/// Draws a segment at each item of `group` into `panel`, in its colour, dash, width and opacity.
pub(super) fn segments(
    layer: &Layer,
    items: &Items,
    group: &Group,
    (fill, ramp): (Fill, Option<Ramped>),
    (x, y): Scales,
    panel: &mut Panel<'static>,
) -> Result<(), Refusal> {
    let x = x.numbers(items)?;
    for path in &group.paths {
        let at = |a, b| (items.number(a, path), items.number(b, path));
        let ends = [at("x", "y"), at("x2", "y2")];
        let mut mark = match (ramp, fill.clone()) {
            (Some(ramp), _) => line(ends, x, y).stroke(ramp, items.number("hue", path)),
            (_, Fill::Keyed(keys, key)) => line(ends, x, y).stroke(keys, key),
            (_, Fill::Fixed(colour)) => line(ends, x, y).color(colour),
            (_, Fill::Theme) => line(ends, x, y),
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
        if let Some(tip) = items.tip(vec![Some(*path); 2]) {
            mark = mark.tip(tip);
        }
        panel.mark(mark);
    }
    Ok(())
}
