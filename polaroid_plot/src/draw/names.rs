//! An axis of names: the names on x of each scale at even places, with their groups under them.

use std::collections::BTreeMap;
use std::rc::Rc;

use polaroid_core::Refusal;
use zink_d3::scale::{self, AnyContinuous, Band};
use zink_figure::Figure;
use zink_figure::axis::{self, Nested};
use zink_figure::scale::ScaleRef;

use super::Row;
use super::facets::Facets;
use super::groups::Group;
use super::items::{Items, items};
use super::scales::scale_key;
use crate::shapes::Shapes;
use crate::spec::{Axis, Field, Fit, Mark, Plot, Scale};
use crate::value::Value;

/// A name on x after its group, which is empty where the layer has no `x_group`.
pub(super) type Name = Nested<String, String>;

/// The x scale of a facet, by the top-level sharing of its panel and the panel's of its facets.
pub(super) type Key = (
    (Option<usize>, Option<usize>),
    (Option<usize>, Option<usize>),
);

/// The names of cells at their ranks on x and on y of a facet, where its cells have names.
pub(super) type Ranks = [Option<Rc<[Name]>>; 2];

/// The scale of a panel's x: of numbers, or of names at even places.
#[derive(Clone, Copy)]
pub(super) enum X {
    Numbers(ScaleRef<AnyContinuous>),
    Names(ScaleRef<Band<Name>>),
}

impl X {
    /// Returns the scale of numbers, refused at the layer's `x` where the axis has names.
    pub(super) fn numbers(
        self,
        items: &Items,
    ) -> Result<ScaleRef<AnyContinuous>, Refusal> {
        match self {
            X::Numbers(x) => Ok(x),
            X::Names(_) => Err(mixed(items)),
        }
    }

    /// Returns the scale of names, none for numbers; refused at an `x` of numbers among names.
    pub(super) fn names(
        self,
        items: &Items,
    ) -> Result<Option<ScaleRef<Band<Name>>>, Refusal> {
        let numbers = items
            .channels
            .named
            .get(&Field::X)
            .is_some_and(|x| x.numbers);
        match self {
            X::Numbers(_) => Ok(None),
            X::Names(_) if numbers => Err(mixed(items)),
            X::Names(x) => Ok(Some(x)),
        }
    }
}

/// Returns the refusal of an `x` of numbers on an axis another layer puts names on.
fn mixed(items: &Items) -> Refusal {
    let why = "another layer puts names on this axis, and this `x` is numbers";
    Refusal::at(&items.place(Field::X), why)
}

/// Returns `group` with only its items that have a name on x, and their names.
pub(super) fn named(
    items: &Items,
    group: &Group,
) -> (Group, Vec<Name>) {
    let (paths, names): (Vec<[usize; 2]>, Vec<Name>) = group
        .paths
        .iter()
        .filter_map(|path| Some((*path, items.name(Field::X, path)?)))
        .unzip();
    let group = Group {
        key: group.key.clone(),
        shape: group.shape.clone(),
        place: group.place,
        paths,
    };
    (group, names)
}

/// Returns the names on `axis` of each scale in `row`, of `cells` or of the other marks, in the
/// order they first come in the frame.
pub(super) fn names(
    plot: &Plot,
    shapes: &Shapes,
    (row, all): (&Row, &[Facets]),
    (axis, cells): (Field, bool),
) -> Result<BTreeMap<Key, Vec<Name>>, Refusal> {
    let mut names: BTreeMap<Key, Vec<Name>> = BTreeMap::new();
    for facets in all {
        let panel = facets.panel;
        let own_layers = shapes
            .layers
            .iter()
            .filter(|channels| channels.cell == panel.cell);
        let mut own: Vec<Name> = Vec::new();
        for (_, channels) in panel
            .args
            .layers
            .iter()
            .zip(own_layers)
            .filter(|(layer, _)| (layer.mark == Mark::Cells) == cells)
            .filter(|(_, channels)| {
                channels
                    .named
                    .get(&axis)
                    .is_some_and(|shape| !shape.numbers)
            })
        {
            let Some(items) = items(panel, channels, row)? else {
                continue;
            };
            for name in items
                .paths()
                .iter()
                .filter_map(|path| items.name(axis, path))
            {
                if !own.contains(&name) {
                    own.push(name);
                }
            }
        }
        if own.is_empty() {
            continue;
        }
        let drawn = match axis {
            Field::X => &panel.args.x_axis,
            _ => &panel.args.y_axis,
        };
        valid_names(drawn, &format!("{}/{axis}_axis", panel.at))?;
        for at in facets.cells([None, None]) {
            let kept = names
                .entry(scale_key(plot, panel, axis, at))
                .or_default();
            for name in &own {
                if !kept.contains(name) {
                    kept.push(name.clone());
                }
            }
        }
    }
    let groups = axis
        .group()
        .map(|group| order(shapes, row, group))
        .unwrap_or_default();
    let texts = order(shapes, row, axis);
    let at = |order: &[String], text: &String| {
        order
            .iter()
            .position(|known| known == text)
    };
    for kept in names.values_mut() {
        kept.sort_by_key(|name| (at(&groups, &name.0), at(&texts, &name.1)));
    }
    Ok(names)
}

/// Returns the texts of the channel `field` over the whole frame, in the order they first come.
fn order(
    shapes: &Shapes,
    row: &Row,
    field: Field,
) -> Vec<String> {
    let mut order: Vec<String> = Vec::new();
    for value in shapes
        .layers
        .iter()
        .filter_map(|channels| {
            channels
                .named
                .get(&field)
        })
        .filter_map(|shape| row.key(shape, false))
        .flat_map(Value::leaves)
        .filter(|value| **value != Value::Null)
    {
        let text = value.text();
        if !order.contains(&text) {
            order.push(text);
        }
    }
    order
}

/// Refuses on an axis of names the fields of an axis of numbers.
fn valid_names(
    axis: &Axis,
    at: &str,
) -> Result<(), Refusal> {
    let numbers = axis
        .limits
        .is_some()
        || axis.scale != Scale::Linear
        || axis.fit != Fit::All
        || axis
            .format
            .is_some();
    if numbers {
        let why =
            "names stand at even places: `limits`, `scale`, `fit` and `format` are for numbers";
        return Err(Refusal::at(at, why));
    }
    Ok(())
}

/// Returns a scale in `figure` of `names` at even places, as matplotlib places bars of 0.8.
pub(super) fn scale(
    names: Vec<Name>,
    figure: &mut Figure<'static>,
) -> X {
    let band = scale::band(names)
        .padding_inner(0.2)
        .padding_outer(0.1);
    X::Names(figure.scale(band))
}

/// Returns the axis of `x` below its panel, each run of names of one group labelled under it.
pub(super) fn axis(x: ScaleRef<Band<Name>>) -> axis::Axis<'static, Band<Name>> {
    axis::bottom(x).group(|name: &Name| name.0.clone())
}
