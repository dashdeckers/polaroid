//! A mark of bars from 0 to `y`, at names or at numbers on x.

use polaroid_core::Refusal;
use rustd3_core::scale::AnyContinuous;
use rustd3_figure::Panel;
use rustd3_figure::mark::{BarY, bar_y};
use rustd3_figure::scale::Position;

use super::groups::Group;
use super::items::Items;
use super::layers::Scales;
use super::names::name;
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
    let ys = group
        .paths
        .iter()
        .map(|path| items.number("y", path));
    match x.names(items)? {
        Some(names) => {
            let xs = group
                .paths
                .iter()
                .map(|path| name(items, "x", path));
            let bars = bar_y(xs.zip(ys), names, y);
            panel.mark(styled(bars, layer, items, group, fill));
        }
        None => {
            let xs = group
                .paths
                .iter()
                .map(|path| items.number("x", path));
            let bars = bar_y(xs.zip(ys), x.numbers(items)?, y);
            panel.mark(styled(bars, layer, items, group, fill));
        }
    }
    Ok(())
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
    if layer.dodge {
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
