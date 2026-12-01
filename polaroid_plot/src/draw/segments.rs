//! The marks of straight lines: a line through the items of a group, or a segment at each item.

use polaroid_core::Refusal;
use zink_d3::scale::AnyContinuous;
use zink_figure::Panel;
use zink_figure::mark::{Line, line};

use super::groups::Group;
use super::items::Items;
use super::layers::Scales;
use super::ramp::RampScale;
use super::spans::Fill;
use crate::spec::{Field, Layer};

/// Draws a line through the items of `group` into `panel`, coloured by the hue of its first.
pub(super) fn lines(
    layer: &Layer,
    items: &Items,
    group: &Group,
    colour: (Fill, Option<RampScale>),
    (x, y): Scales,
    panel: &mut Panel<'static>,
) -> Result<(), Refusal> {
    let points: Vec<(f64, f64)> = group
        .paths
        .iter()
        .map(|path| (items.number(Field::X, path), items.number(Field::Y, path)))
        .collect();
    let hue = group
        .paths
        .first()
        .map_or(f64::NAN, |path| items.number(Field::Hue, path));
    let mark = line(points, x.numbers_scale(items)?, y);
    panel.mark(stroked(mark, layer, items, (colour, hue), &group.paths));
    Ok(())
}

/// Draws a segment at each item of `group` into `panel`, in its colour, dash, width and opacity.
pub(super) fn segments(
    layer: &Layer,
    items: &Items,
    group: &Group,
    colour: (Fill, Option<RampScale>),
    (x, y): Scales,
    panel: &mut Panel<'static>,
) -> Result<(), Refusal> {
    let x = x.numbers_scale(items)?;
    for path in &group.paths {
        let at = |a, b| (items.number(a, path), items.number(b, path));
        let ends = [
            at(Field::X, Field::Y),
            at(Field::X2, Field::Y2),
        ];
        let hue = items.number(Field::Hue, path);
        let mark = line(ends, x, y);
        panel.mark(stroked(
            mark,
            layer,
            items,
            (colour.clone(), hue),
            &[*path; 2],
        ));
    }
    Ok(())
}

/// Returns `mark` along the ramp at `hue` or in its fill, in the layer's dash, opacity and width.
fn stroked(
    mark: Line<'static, AnyContinuous, AnyContinuous>,
    layer: &Layer,
    items: &Items,
    ((fill, ramp), hue): ((Fill, Option<RampScale>), f64),
    paths: &[[usize; 2]],
) -> Line<'static, AnyContinuous, AnyContinuous> {
    let mut mark = match (ramp, fill) {
        (Some(ramp), _) => mark.stroke(ramp, hue),
        (_, Fill::Hue(hues, text)) => mark.stroke(hues, text),
        (_, Fill::Fixed(colour)) => mark.color(colour),
        (_, Fill::Theme) => mark,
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
    if let Some(tip) = items.tip(paths) {
        mark = mark.tip(tip);
    }
    mark
}
