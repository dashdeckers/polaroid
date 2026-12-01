//! A mark of dots: its marker, size and colours, at numbers or at names on x.

use polaroid_core::Refusal;
use zink_d3::scale::AnyContinuous;
use zink_d3::shape::Symbol;
use zink_figure::Panel;
use zink_figure::mark::{Dots, dots};
use zink_figure::scale::Position;

use super::groups::Group;
use super::items::Items;
use super::layers::{Scales, Scene};
use super::names::with_names;
use super::ramp::RampScale;
use super::spans::Fill;
use crate::spec::{Field, Fillstyle, Layer, Marker};
use crate::value::Value;

/// The dots of one group: the scene, the layer, its items, the group and its ramp.
#[derive(Clone, Copy)]
pub(super) struct DotGroup<'d> {
    pub scene: &'d Scene<'d>,
    pub layer: &'d Layer,
    pub items: &'d Items<'d>,
    pub group: &'d Group,
    pub ramp: Option<RampScale>,
}

/// Draws the dots of the group into `panel`, at its names on x or at its numbers.
pub(super) fn dotted(
    dotted: &DotGroup,
    fill: Fill,
    (x, y): Scales,
    panel: &mut Panel<'static>,
) -> Result<(), Refusal> {
    let DotGroup { items, group, .. } = dotted;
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
            let points: Vec<_> = xs
                .into_iter()
                .zip(ys(&group))
                .collect();
            let dotted = DotGroup {
                group: &group,
                ..*dotted
            };
            panel.mark(styled(&dotted, fill, dots(points, names, y)));
        }
        None => {
            let xs = group
                .paths
                .iter()
                .map(|path| items.number(Field::X, path));
            let points: Vec<_> = xs
                .zip(ys(group))
                .collect();
            panel.mark(styled(
                dotted,
                fill,
                dots(points, x.numbers_scale(items)?, y),
            ));
        }
    }
    Ok(())
}

/// Returns `mark` in the group's colour, marker, size, opacity, tips and slot beside the others.
fn styled<P: Position>(
    DotGroup {
        scene,
        layer,
        items,
        group,
        ramp,
    }: &DotGroup,
    fill: Fill,
    mark: Dots<'static, P, AnyContinuous>,
) -> Dots<'static, P, AnyContinuous> {
    let mut mark = match fill {
        Fill::Hue(hues, text) => mark.fill(hues, text),
        Fill::Fixed(colour) => mark.color(colour),
        Fill::Theme => mark,
    }
    .symbol(symbol(scene, items, layer, group))
    .hollow(layer.fillstyle == Some(Fillstyle::None));
    if let Some(ramp) = ramp {
        let numbers: Vec<f64> = group
            .paths
            .iter()
            .map(|path| items.number(Field::Hue, path))
            .collect();
        mark = mark.fill_by(*ramp, numbers);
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
    if let Some(tip) = items.tip(&group.paths) {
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
        .fields
        .get(&Field::Shape);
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
        .kept(shape, false)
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
