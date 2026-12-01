//! A mark of bars from 0 to `y`, at names or at numbers on x.

use polaroid_core::Refusal;
use zink_d3::scale::AnyContinuous;
use zink_figure::Panel;
use zink_figure::mark::{BarY, bar_y};
use zink_figure::scale::{Position, ScaleRef};

use super::groups::Group;
use super::items::Items;
use super::layers::{Scales, Scene};
use super::names::{X, with_names};
use super::spans::Fill;
use crate::spec::{Field, Layer};

/// Draws a bar at each item of `group` into `panel`, in its colour, beside the others if dodged.
pub(super) fn bars(
    scene: &Scene,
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
            .map(|path| items.number(Field::Y, path))
            .collect()
    };
    match x.names_scale(items)? {
        Some(names) => {
            let (group, xs) = with_names(items, group);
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
                .map(|path| items.number(Field::X, path));
            let x = x.numbers_scale(items)?;
            let rows = xs
                .zip(ys(group))
                .chain(spacers(scene, items, x));
            let bars = bar_y(rows, x, y);
            panel.mark(styled(bars, layer, items, group, fill));
        }
    }
    Ok(())
}

/// Returns a row of no height at each x of the layer drawn on the scale `x`, for one width on it.
fn spacers(
    scene: &Scene,
    items: &Items,
    x: ScaleRef<AnyContinuous>,
) -> Vec<(f64, f64)> {
    let on: Vec<(usize, usize)> = scene
        .scaled
        .iter()
        .filter(|(.., (other, _), _)| matches!(other, X::Numbers(other) if *other == x))
        .map(|(facet, ..)| *facet)
        .collect();
    let mut xs: Vec<f64> = items
        .paths()
        .iter()
        .filter(|path| {
            scene
                .facets
                .holding(
                    scene
                        .facets
                        .place(items.channels.depth, path),
                )
                .iter()
                .any(|facet| on.contains(facet))
        })
        .map(|path| items.number(Field::X, path))
        .filter(|x| x.is_finite())
        .collect();
    xs.sort_by(f64::total_cmp);
    xs.dedup();
    xs.into_iter()
        .map(|x| (x, f64::NAN))
        .collect()
}

/// Returns `bars` in the colour of the group's hue, its tips, and its slot beside the others.
fn styled<P: Position>(
    bars: BarY<P, AnyContinuous>,
    layer: &Layer,
    items: &Items,
    group: &Group,
    fill: Fill,
) -> BarY<P, AnyContinuous> {
    let mut bars = match fill {
        Fill::Hue(hues, text) => bars.fill(hues, text),
        Fill::Fixed(_) | Fill::Theme => bars,
    };
    if layer
        .dodge
        .unwrap_or(layer.hue.is_some())
    {
        bars = bars.dodge();
    }
    if let Some(tip) = items.tip(&group.paths) {
        bars = bars.tip(tip);
    }
    bars
}
