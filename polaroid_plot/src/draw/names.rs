//! An axis of names: the names on x of each scale at even places, with their groups under them.

use std::collections::BTreeMap;

use polaroid_core::Refusal;
use rustd3_core::scale::{self, AnyContinuous, Band};
use rustd3_figure::Figure;
use rustd3_figure::axis::{self, Nested};
use rustd3_figure::scale::ScaleRef;

use super::Row;
use super::facets::Facets;
use super::items::{Items, items};
use crate::shapes::Shapes;
use crate::spec::{Axis, Fit, Plot, Scale, key};

/// A name on x after its group, which is empty where the layer has no `x_group`.
pub(super) type Name = Nested<String, String>;

/// The x scale of a facet, by the top-level sharing of its panel and the panel's of its facets.
pub(super) type Key = (
    (Option<usize>, Option<usize>),
    (Option<usize>, Option<usize>),
);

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
    let why = "another layer puts names on this axis, so this `x` is names too";
    Refusal::at(&items.place("x"), why)
}

/// Returns the name of the item at `path`, after its group.
pub(super) fn name(
    items: &Items,
    path: &[usize; 2],
) -> Name {
    Nested(
        items
            .text("x_group", path)
            .unwrap_or_default(),
        items
            .text("x", path)
            .unwrap_or_default(),
    )
}

/// Returns the names on x of each x scale in `row`, in the order they first come in its layers.
pub(super) fn names(
    plot: &Plot,
    shapes: &Shapes,
    row: &Row,
    all: &[Facets],
) -> Result<BTreeMap<Key, Vec<Name>>, Refusal> {
    let mut names: BTreeMap<Key, Vec<Name>> = BTreeMap::new();
    for ((place, cell, panel), facets) in plot
        .grid()
        .into_iter()
        .zip(all)
    {
        let mut own: Vec<Name> = Vec::new();
        for channels in shapes
            .layers
            .iter()
            .filter(|channels| channels.cell == cell)
            .filter(|channels| {
                channels
                    .named
                    .get("x")
                    .is_some_and(|x| !x.numbers)
            })
        {
            let Some(items) = items(facets.split, channels, row)? else {
                continue;
            };
            for path in items.paths() {
                let name = name(&items, path);
                if !own.contains(&name) {
                    own.push(name);
                }
            }
        }
        if own.is_empty() {
            continue;
        }
        valid_names(&panel.x_axis, &format!("{place}/x_axis"))?;
        for at in facets.cells([None, None]) {
            let kept = names
                .entry((key(plot.sharex, false, cell), key(panel.sharex, true, at)))
                .or_default();
            for name in &own {
                if !kept.contains(name) {
                    kept.push(name.clone());
                }
            }
        }
    }
    Ok(names)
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
