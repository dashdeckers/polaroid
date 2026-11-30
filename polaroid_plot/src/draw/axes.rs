//! The axes of each facet: ticks of numbers, names or ranks, and the title of each side.

use std::rc::Rc;

use zink_d3::format;
use zink_d3::scale::AnyContinuous;
use zink_figure::scale::Kind;
use zink_figure::{Figure, axis};

use super::names::{self, Name, X};
use super::scales::Facet;
use crate::shapes::{Channels, GridPanel};
use crate::spec::{Axis, Field, Layer, Mark};

/// Draws the axes of each of `facets` of `panel`, titled by its axis or else by `own` layers.
pub(super) fn axes(
    panel: &GridPanel,
    own: &[&Channels],
    facets: &[Facet],
    faceted: bool,
    figure: &mut Figure<'static>,
) {
    let GridPanel { args, .. } = panel;
    let label = |axis: &Axis, field: Field| {
        axis.label
            .clone()
            .or_else(|| first(&args.layers, own, field))
            .unwrap_or_default()
    };
    let (x_axis, y_axis) = (&args.x_axis, &args.y_axis);
    let (x_label, y_label) = (label(x_axis, Field::X), label(y_axis, Field::Y));
    for (_, cell, (x, y), [x_ranks, y_ranks]) in facets {
        let drawn = figure.panel_at(cell.clone());
        let x_title = (x_axis, faceted, x_label.clone());
        match x {
            X::Numbers(x) => {
                drawn.axis(titled(numbers(x_axis, axis::bottom(*x), x_ranks), x_title))
            }
            X::Names(x) => drawn.axis(titled(names::axis(*x), x_title)),
        };
        let y_title = (y_axis, faceted, y_label.clone());
        drawn.axis(titled(numbers(y_axis, axis::left(*y), y_ranks), y_title));
    }
}

/// Returns `drawn` titled `label`: one title a side if `faceted`, else each kept if written.
fn titled<S: Kind>(
    drawn: axis::Axis<'static, S>,
    (axis, faceted, label): (&Axis, bool, String),
) -> axis::Axis<'static, S> {
    drawn
        .share_label(faceted)
        .keep_label(!faceted && axis.label.is_some())
        .label(label)
}

/// Returns `drawn` ticked at the ranks of `ranks`, else with minor ticks in the format of `axis`.
fn numbers(
    axis: &Axis,
    drawn: axis::Axis<'static, AnyContinuous>,
    ranks: &Option<Rc<[Name]>>,
) -> axis::Axis<'static, AnyContinuous> {
    if let Some(ranks) = ranks {
        return ranked(drawn, Rc::clone(ranks));
    }
    let drawn = drawn.minor(true);
    match axis
        .format
        .as_deref()
        .map(format::format)
    {
        Some(Ok(written)) => drawn.format(move |number| written.format(*number)),
        _ => drawn,
    }
}

/// Returns the column of `axis` of a panel's first line or dots, else of any layer, for its title.
fn first(
    layers: &[Layer],
    channels: &[&Channels],
    axis: Field,
) -> Option<String> {
    let both = || {
        layers
            .iter()
            .zip(channels)
    };
    both()
        .filter(|(layer, _)| matches!(layer.mark, Mark::Line | Mark::Dots))
        .chain(both())
        .find_map(|(_, channels)| {
            channels
                .named
                .get(&axis)
        })
        .map(|shape| {
            shape
                .name
                .to_string()
        })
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
