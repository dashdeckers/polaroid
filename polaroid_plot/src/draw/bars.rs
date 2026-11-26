//! A mark of bars from 0 to `y`, at names or at numbers on x.

use polaroid_core::Refusal;
use rustd3_core::scale::AnyContinuous;
use rustd3_figure::Panel;
use rustd3_figure::mark::{BarY, bar_y};
use rustd3_figure::scale::Position;

use super::groups::Group;
use super::items::Items;
use super::layers::Scales;
use super::names::named;
use super::spans::Fill;
use crate::spec::Layer;

/// Draws a bar at each item of `group` into `panel`, in its colour, beside the others if dodged.
pub(super) fn bars(
    layer: &Layer,
    items: &Items,
    group: &Group,
    fill: Fill,
    (x, y): Scales,
    panel: &mut Panel<'static>,
) -> Result<(), Refusal> {
    let ys = |group: &Group| -> Vec<f64> {
        group
            .paths
            .iter()
            .map(|path| items.number("y", path))
            .collect()
    };
    match x.names(items)? {
        Some(names) => {
            let (group, xs) = named(items, group);
            let bars = bar_y(
                xs.into_iter()
                    .zip(ys(&group)),
                names,
                y,
            );
            panel.mark(styled(bars, layer, items, &group, fill));
        }
        None => {
            let xs = group
                .paths
                .iter()
                .map(|path| items.number("x", path));
            let rows = xs
                .zip(ys(group))
                .chain(spacers(items));
            let bars = bar_y(rows, x.numbers(items)?, y);
            panel.mark(styled(bars, layer, items, group, fill));
        }
    }
    Ok(())
}

/// Returns a row of no height at each x of the layer, so that every mark of it takes one width.
fn spacers(items: &Items) -> Vec<(f64, f64)> {
    let mut xs: Vec<f64> = items
        .paths()
        .iter()
        .map(|path| items.number("x", path))
        .filter(|x| x.is_finite())
        .collect();
    xs.sort_by(f64::total_cmp);
    xs.dedup();
    xs.into_iter()
        .map(|x| (x, f64::NAN))
        .collect()
}

/// Returns `bars` in the colour of the group's key, its tips, and its slot beside the others.
fn styled<P: Position>(
    bars: BarY<P, AnyContinuous>,
    layer: &Layer,
    items: &Items,
    group: &Group,
    fill: Fill,
) -> BarY<P, AnyContinuous> {
    let mut bars = match fill {
        Fill::Keyed(keys, key) => bars.fill(keys, key),
        Fill::Fixed(_) | Fill::Theme => bars,
    };
    if layer
        .dodge
        .unwrap_or(layer.hue.is_some())
    {
        bars = bars.dodge();
    }
    let paths = group
        .paths
        .iter()
        .copied()
        .map(Some)
        .collect();
    if let Some(tip) = items.tip(paths) {
        bars = bars.tip(tip);
    }
    bars
}
