//! A mark of dots: its marker, size and colours, at numbers or at names on x.

use polaroid_core::Refusal;
use rustd3_core::scale::AnyContinuous;
use rustd3_core::shape::Symbol;
use rustd3_figure::Panel;
use rustd3_figure::mark::{Dots, dots};
use rustd3_figure::scale::Position;

use super::groups::Group;
use super::items::Items;
use super::layers::{Scales, Scene};
use super::names::named;
use super::ramp::Ramped;
use super::spans::Fill;
use crate::spec::{Fillstyle, Layer, Marker};
use crate::value::Value;

/// The layer, its items and one group of them, with the group's colour or ramp.
#[derive(Clone, Copy)]
pub(super) struct Dotted<'d> {
    pub scene: &'d Scene<'d>,
    pub layer: &'d Layer,
    pub items: &'d Items<'d>,
    pub group: &'d Group,
    pub ramp: Option<Ramped>,
}

/// Draws the dots of the group into `panel`, at its names on x or at its numbers.
pub(super) fn dotted(
    drawn: &Dotted,
    fill: Fill,
    (x, y): Scales,
    panel: &mut Panel<'static>,
) -> Result<(), Refusal> {
    let Dotted { items, group, .. } = drawn;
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
            let points: Vec<_> = xs
                .into_iter()
                .zip(ys(&group))
                .collect();
            let drawn = Dotted {
                group: &group,
                ..*drawn
            };
            panel.mark(styled(&drawn, fill, dots(points, names, y)));
        }
        None => {
            let xs = group
                .paths
                .iter()
                .map(|path| items.number("x", path));
            let points: Vec<_> = xs
                .zip(ys(group))
                .collect();
            panel.mark(styled(drawn, fill, dots(points, x.numbers(items)?, y)));
        }
    }
    Ok(())
}

/// Returns `mark` in the group's colour, marker, size, opacity, tips and slot beside the others.
fn styled<P: Position>(
    Dotted {
        scene,
        layer,
        items,
        group,
        ramp,
    }: &Dotted,
    fill: Fill,
    mark: Dots<'static, P, AnyContinuous>,
) -> Dots<'static, P, AnyContinuous> {
    let mut mark = match fill {
        Fill::Keyed(keys, key) => mark.fill(keys, key),
        Fill::Fixed(colour) => mark.color(colour),
        Fill::Theme => mark,
    }
    .symbol(symbol(scene, items, layer, group))
    .hollow(layer.fillstyle == Some(Fillstyle::None));
    if let Some(ramp) = ramp {
        let hues: Vec<f64> = group
            .paths
            .iter()
            .map(|path| items.number("hue", path))
            .collect();
        mark = mark.fill_by(*ramp, hues);
    }
    if let Some(size) = layer.size {
        mark = mark.r(size / 2.0);
    }
    if let Some(opacity) = layer.opacity {
        mark = mark.opacity(opacity);
    }
    if layer.dodge == Some(true) {
        mark = mark.dodge();
    }
    let paths = group
        .paths
        .iter()
        .copied()
        .map(Some)
        .collect();
    if let Some(tip) = items.tip(paths) {
        mark = mark.tip(tip);
    }
    mark
}

/// Returns the marker of `group`: of its `shape` by the place of its value, else the layer's.
fn symbol(
    scene: &Scene,
    items: &Items,
    layer: &Layer,
    group: &Group,
) -> Symbol {
    let shape = items
        .channels
        .named
        .get("shape");
    let (Some(shape), Some(value)) = (shape, &group.shape) else {
        return match layer.marker {
            None | Some(Marker::Circle) => Symbol::Circle,
            Some(Marker::Cross) => Symbol::Cross,
            Some(Marker::Diamond) => Symbol::Diamond,
            Some(Marker::Square) => Symbol::Square,
            Some(Marker::Star) => Symbol::Star,
            Some(Marker::Triangle) => Symbol::Triangle,
            Some(Marker::Wye) => Symbol::Wye,
            Some(Marker::Plus) => Symbol::Plus,
            Some(Marker::Times) => Symbol::Times,
        };
    };
    let place = scene
        .row
        .key(shape, false)
        .into_iter()
        .flat_map(Value::leaves)
        .position(|known| known.text() == *value)
        .unwrap_or_default();
    Symbol::FILL
        .iter()
        .cycle()
        .nth(place)
        .copied()
        .unwrap_or(Symbol::Circle)
}
