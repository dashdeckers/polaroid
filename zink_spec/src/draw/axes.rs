//! The axes of each facet: ticks of numbers, names or ranks, and the title of each side.

use std::rc::Rc;

use zink_d3::format;
use zink_d3::scale::AnyContinuous;
use zink_figure::scale::Kind;
use zink_figure::{Figure, axis};

use super::names::{self, Name, X};
use super::scales::Facet;
use crate::columns::Channels;
use crate::spec::{Axis, Field, Layer, Mark, Panel};

/// Draws the axes of each facet in `scaled`, titled by the labels in `args`, else by `own` columns.
pub(super) fn axes(
    args: &Panel,
    own: &[&Channels],
    scaled: &[Facet],
    faceted: bool,
    figure: &mut Figure<'static>,
) {
    let label = |axis: &Axis, field: Field| {
        axis.label
            .clone()
            .or_else(|| axis_label(&args.layers, own, field))
            .unwrap_or_default()
    };
    let (x_axis, y_axis) = (&args.x_axis, &args.y_axis);
    let (x_label, y_label) = (label(x_axis, Field::X), label(y_axis, Field::Y));
    for (_, cell, (x, y), [x_ranks, y_ranks]) in scaled {
        let panel = figure.panel_at(cell.clone());
        let x_title = (x_axis, faceted, x_label.clone());
        match x {
            X::Numbers(x) => panel.axis(titled(ticked(x_axis, axis::bottom(*x), x_ranks), x_title)),
            X::Names(x) => panel.axis(titled(names::axis(*x), x_title)),
        };
        let y_title = (y_axis, faceted, y_label.clone());
        panel.axis(titled(ticked(y_axis, axis::left(*y), y_ranks), y_title));
    }
}

/// Returns `ticks` with its title: one a side if `faceted`, else its own where written.
fn titled<S: Kind>(
    ticks: axis::Axis<'static, S>,
    (axis, faceted, label): (&Axis, bool, String),
) -> axis::Axis<'static, S> {
    ticks
        .share_label(faceted)
        .keep_label(!faceted && axis.label.is_some())
        .label(label)
}

/// Returns `ticks` ticked at the ranks of `ranks`, else with minor ticks in the format of `axis`.
fn ticked(
    axis: &Axis,
    ticks: axis::Axis<'static, AnyContinuous>,
    ranks: &Option<Rc<[Name]>>,
) -> axis::Axis<'static, AnyContinuous> {
    if let Some(ranks) = ranks {
        return ranked(ticks, Rc::clone(ranks));
    }
    let ticks = ticks.minor(true);
    match axis
        .format
        .as_deref()
        .map(format::format)
    {
        Some(Ok(format)) => ticks.format(move |number| format.format(*number)),
        _ => ticks,
    }
}

/// Returns the label of `axis`: the column of a panel's first line or dots on it, else any layer's.
fn axis_label(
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
                .fields
                .get(&axis)
        })
        .map(|channel| {
            channel
                .name
                .to_string()
        })
}

/// Returns `ticks` with a tick at each rank, written with its name, and its groups under them.
pub(super) fn ranked(
    ticks: axis::Axis<'static, AnyContinuous>,
    names: Rc<[Name]>,
) -> axis::Axis<'static, AnyContinuous> {
    let grouped = Rc::clone(&names);
    let at = |names: &[Name], rank: &f64| {
        names
            .get(rank.round() as usize)
            .cloned()
    };
    ticks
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
