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
use crate::shapes::Shapes;
use crate::spec::{Axis, Fit, Mark, Plot, Scale, key};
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
            .get("x")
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
    Refusal::at(&items.place("x"), why)
}

/// Returns the name on `axis` of the item at `path`, after its group; none where either is null.
pub(super) fn name(
    items: &Items,
    axis: &str,
    path: &[usize; 2],
) -> Option<Name> {
    let field = format!("{axis}_group");
    let group = match items
        .channels
        .named
        .contains_key(field.as_str())
    {
        true => items.named(&field, path)?,
        false => String::new(),
    };
    Some(Nested(group, items.named(axis, path)?))
}

/// Returns `group` with only its items that have a name on x, and their names.
pub(super) fn named(
    items: &Items,
    group: &Group,
) -> (Group, Vec<Name>) {
    let (paths, names): (Vec<[usize; 2]>, Vec<Name>) = group
        .paths
        .iter()
        .filter_map(|path| Some((*path, name(items, "x", path)?)))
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
    (axis, cells): (&str, bool),
) -> Result<BTreeMap<Key, Vec<Name>>, Refusal> {
    let mut names: BTreeMap<Key, Vec<Name>> = BTreeMap::new();
    for ((place, cell, panel), facets) in plot
        .grid()
        .into_iter()
        .zip(all)
    {
        let own_layers = shapes
            .layers
            .iter()
            .filter(|channels| channels.cell == cell);
        let mut own: Vec<Name> = Vec::new();
        for (_, channels) in panel
            .layers
            .iter()
            .zip(own_layers)
            .filter(|(layer, _)| (layer.mark == Mark::Cells) == cells)
            .filter(|(_, channels)| {
                channels
                    .named
                    .get(axis)
                    .is_some_and(|shape| !shape.numbers)
            })
        {
            let Some(items) = items(facets.split, channels, row)? else {
                continue;
            };
            for name in items
                .paths()
                .iter()
                .filter_map(|path| name(&items, axis, path))
            {
                if !own.contains(&name) {
                    own.push(name);
                }
            }
        }
        if own.is_empty() {
            continue;
        }
        let (drawn, share, own_share) = match axis {
            "x" => (&panel.x_axis, plot.sharex, panel.sharex),
            _ => (&panel.y_axis, plot.sharey, panel.sharey),
        };
        valid_names(drawn, &format!("{place}/{axis}_axis"))?;
        for at in facets.cells([None, None]) {
            let kept = names
                .entry((key(share, false, cell), key(own_share, true, at)))
                .or_default();
            for name in &own {
                if !kept.contains(name) {
                    kept.push(name.clone());
                }
            }
        }
    }
    let (groups, texts) = (
        order(shapes, row, &format!("{axis}_group")),
        order(shapes, row, axis),
    );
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

/// Returns the texts of the channel `name` over the whole frame, in the order they first come.
fn order(
    shapes: &Shapes,
    row: &Row,
    name: &str,
) -> Vec<String> {
    let mut order: Vec<String> = Vec::new();
    for value in shapes
        .layers
        .iter()
        .filter_map(|channels| {
            channels
                .named
                .get(name)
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

/// Returns the rank of the item at `path` among `names` on `axis`, else its number there.
pub(super) fn rank(
    items: &Items,
    axis: &str,
    names: Option<&[Name]>,
    path: &[usize; 2],
) -> f64 {
    let Some(names) = names else {
        return items.number(axis, path);
    };
    name(items, axis, path)
        .and_then(|name| {
            names
                .iter()
                .position(|known| *known == name)
        })
        .map_or(f64::NAN, |rank| rank as f64)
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

/// Returns `drawn` with a tick at each rank, written with its name, and its groups under them.
pub(super) fn ranked(
    drawn: axis::Axis<'static, AnyContinuous>,
    names: Rc<[Name]>,
) -> axis::Axis<'static, AnyContinuous> {
    let grouped = Rc::clone(&names);
    let at = |names: &[Name], rank: &f64| {
        names
            .get(rank.round() as usize)
            .cloned()
    };
    drawn
        .values((0..names.len()).map(|rank| rank as f64))
        .format(move |rank| {
            at(&names, rank)
                .map(|name| name.1)
                .unwrap_or_default()
        })
        .group(move |rank| {
            at(&grouped, rank)
                .map(|name| name.0)
                .unwrap_or_default()
        })
}
