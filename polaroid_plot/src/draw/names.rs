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
use super::scales::sharing;
use crate::columns::Columns;
use crate::spec::{Axis, Field, Fit, Mark, Plot, Scale};
use crate::value::Value;

/// A name on x after its group, which is empty where the layer has no `x_group`.
pub(super) type Name = Nested<String, String>;

/// The panels and facets one scale on an axis is shared by, as `sharex` or `sharey` says.
pub(super) type Sharing = (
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
    pub(super) fn numbers_scale(
        self,
        items: &Items,
    ) -> Result<ScaleRef<AnyContinuous>, Refusal> {
        match self {
            X::Numbers(x) => Ok(x),
            X::Names(_) => Err(mixed(items)),
        }
    }

    /// Returns the scale of names, none for numbers; refused at an `x` of numbers among names.
    pub(super) fn names_scale(
        self,
        items: &Items,
    ) -> Result<Option<ScaleRef<Band<Name>>>, Refusal> {
        let numbers = items
            .channels
            .fields
            .get(&Field::X)
            .is_some_and(|x| x.of_numbers);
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
pub(super) fn with_names(
    items: &Items,
    group: &Group,
) -> (Group, Vec<Name>) {
    let (paths, names): (Vec<[usize; 2]>, Vec<Name>) = group
        .paths
        .iter()
        .filter_map(|path| Some((*path, items.name(Field::X, path)?)))
        .unzip();
    let group = Group {
        hue: group.hue.clone(),
        shape: group.shape.clone(),
        place: group.place,
        paths,
    };
    (group, names)
}

/// Returns the names on `axis` of each scale, of `cells` or of other marks, in the frame's order.
pub(super) fn gathered(
    plot: &Plot,
    columns: &Columns,
    (row, all): (&Row, &[Facets]),
    (axis, cells): (Field, bool),
) -> Result<BTreeMap<Sharing, Vec<Name>>, Refusal> {
    let mut names: BTreeMap<Sharing, Vec<Name>> = BTreeMap::new();
    for facets in all {
        let panel = facets.panel;
        let own_layers = columns
            .layers
            .iter()
            .filter(|channels| channels.grid_at == panel.grid_at);
        let mut own: Vec<Name> = Vec::new();
        for (_, channels) in panel
            .args
            .layers
            .iter()
            .zip(own_layers)
            .filter(|(layer, _)| (layer.mark == Mark::Cells) == cells)
            .filter(|(_, channels)| {
                channels
                    .fields
                    .get(&axis)
                    .is_some_and(|channel| !channel.of_numbers)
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
        let args = match axis {
            Field::X => &panel.args.x_axis,
            _ => &panel.args.y_axis,
        };
        valid_names(args, &format!("{}/{axis}_axis", panel.at))?;
        for facet in facets.holding([None, None]) {
            let shared = names
                .entry(sharing(plot, panel, axis, facet))
                .or_default();
            for name in &own {
                if !shared.contains(name) {
                    shared.push(name.clone());
                }
            }
        }
    }
    let groups = axis
        .group()
        .map(|group| order(columns, row, group))
        .unwrap_or_default();
    let texts = order(columns, row, axis);
    let at = |order: &[String], text: &String| {
        order
            .iter()
            .position(|known| known == text)
    };
    for shared in names.values_mut() {
        shared.sort_by_key(|name| (at(&groups, &name.0), at(&texts, &name.1)));
    }
    Ok(names)
}

/// Returns the texts of the channel `field` over the whole frame, in the order they first come.
fn order(
    columns: &Columns,
    row: &Row,
    field: Field,
) -> Vec<String> {
    let mut order: Vec<String> = Vec::new();
    for value in columns
        .layers
        .iter()
        .filter_map(|channels| {
            channels
                .fields
                .get(&field)
        })
        .filter_map(|channel| row.kept(channel, false))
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
