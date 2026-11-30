//! The scales of each facet: of numbers fitted or limited as its axis says, or of names.

use std::collections::BTreeMap;
use std::rc::Rc;

use polaroid_core::Refusal;
use zink_d3::scale::{self, AnyContinuous};
use zink_figure::Figure;
use zink_figure::layout::Cell;
use zink_figure::scale::{Fit as Fitted, ScaleRef};

use super::Row;
use super::facets::Facets;
use super::layers::Scales;
use super::names::{self, Key, Name, Ranks, X};
use super::tracks::Tracks;
use crate::shapes::{GridPanel, Shape, Shapes};
use crate::spec::{Axis, Field, Fit, Limit, Plot, Scale, key};
use crate::valid::valid_limits;

/// A facet by its row and column in its panel, with its cell, its scales and its cells' ranks.
pub(super) type Facet = ((usize, usize), Cell, Scales, Ranks);

/// The names and the ranks of each scale of a figure, and the scales made so far, by key.
pub(super) struct FigureScales {
    names: BTreeMap<Key, Vec<Name>>,
    ranks: [BTreeMap<Key, Vec<Name>>; 2],
    xs: BTreeMap<Key, X>,
    ys: BTreeMap<Key, ScaleRef<AnyContinuous>>,
}

impl FigureScales {
    /// Gathers the names on x of each scale in `row`, and the ranks of cells on x and on y.
    pub(super) fn new(
        plot: &Plot,
        shapes: &Shapes,
        row: &Row,
        all: &[Facets],
    ) -> Result<FigureScales, Refusal> {
        Ok(FigureScales {
            names: names::names(plot, shapes, (row, all), (Field::X, false))?,
            ranks: [
                names::names(plot, shapes, (row, all), (Field::X, true))?,
                names::names(plot, shapes, (row, all), (Field::Y, true))?,
            ],
            xs: BTreeMap::new(),
            ys: BTreeMap::new(),
        })
    }

    /// Returns each facet of `facets` with its scales, each made in `figure` the first time.
    pub(super) fn facets(
        &mut self,
        plot: &Plot,
        facets: &Facets,
        (tracks, row): (&Tracks, &Row),
        figure: &mut Figure<'static>,
    ) -> Result<Vec<Facet>, Refusal> {
        let GridPanel {
            at: place,
            cell,
            args: panel,
            limits: [x_read, y_read],
            ..
        } = facets.panel;
        let [x_limits, y_limits] = [
            (&panel.x_axis, x_read),
            (&panel.y_axis, y_read),
        ]
        .map(|(axis, read)| limits(axis, read, row));
        let [x_ranks, y_ranks] = &self.ranks;
        let mut scales = Vec::new();
        for at in facets.cells([None, None]) {
            let kx = scale_key(plot, facets.panel, Field::X, at);
            let ky = scale_key(plot, facets.panel, Field::Y, at);
            let ranked = [
                x_ranks.get(&kx),
                y_ranks.get(&ky),
            ]
            .map(|names| names.map(|names| Rc::from(names.as_slice())));
            let named = self
                .names
                .get(&kx)
                .cloned();
            if let (Some(_), [Some(_), _]) = (&named, &ranked) {
                let why = "cells stand names at their ranks, other marks at even places: give the \
                           cells an x of their own";
                return Err(Refusal::at(&format!("{place}/x_axis"), why));
            }
            let x = *self
                .xs
                .entry(kx)
                .or_insert_with(|| match named {
                    Some(named) => names::scale(named, figure),
                    None => X::Numbers(fitted(&panel.x_axis, x_limits, figure)),
                });
            let y = *self
                .ys
                .entry(ky)
                .or_insert_with(|| fitted(&panel.y_axis, y_limits, figure));
            scales.push((at, tracks.cell(*cell, at), (x, y), ranked));
        }
        Ok(scales)
    }
}

/// Returns the key of the scale on `axis` of the facet at `at` of `panel`, by both sharings.
pub(super) fn scale_key(
    plot: &Plot,
    panel: &GridPanel,
    axis: Field,
    at: (usize, usize),
) -> Key {
    let (top, own) = match axis {
        Field::X => (plot.sharex, panel.args.sharex),
        _ => (plot.sharey, panel.args.sharey),
    };
    (key(top, false, panel.cell), key(own, true, at))
}

/// Returns the limits of `axis`, each a number or `read` in `row`; none where they do not rise.
fn limits(
    axis: &Axis,
    read: &[Option<Shape>; 2],
    row: &Row,
) -> Option<[f64; 2]> {
    let limits = axis
        .limits
        .as_ref()?;
    let mut ends = [f64::NAN; 2];
    for ((end, limit), shape) in ends
        .iter_mut()
        .zip(limits)
        .zip(read)
    {
        *end = match limit {
            Limit::Number(number) => *number,
            Limit::Expr(_) => shape
                .as_ref()
                .and_then(|shape| row.value(shape))
                .map_or(f64::NAN, |value| value.number()),
        };
    }
    valid_limits(ends, axis.scale, "")
        .is_ok()
        .then_some(ends)
}

/// Returns the scale of `axis` over `limits` in `figure`, or fitted as the axis says.
fn fitted(
    axis: &Axis,
    limits: Option<[f64; 2]>,
    figure: &mut Figure<'static>,
) -> ScaleRef<AnyContinuous> {
    let kind: AnyContinuous = match axis.scale {
        Scale::Linear => scale::linear().into(),
        Scale::Log => scale::log().into(),
        Scale::Symlog => scale::symlog().into(),
        Scale::Sqrt => scale::sqrt().into(),
    };
    match (limits, axis.fit) {
        (Some(limits), _) => figure.scale(kind.domain(limits)),
        (None, Fit::All) => figure.fit(kind),
        (None, Fit::Visible) => figure.fit_with(kind, Fitted::Visible),
        (None, Fit::Robust) => figure.fit_with(kind, Fitted::Middle(0.96)),
    }
}
