//! The scales of each facet: of numbers fitted or limited as its axis says, or of names.

use std::collections::BTreeMap;
use std::rc::Rc;

use zink_d3::scale::{self, AnyContinuous};
use zink_figure::Figure;
use zink_figure::layout::Cell;
use zink_figure::scale::{Fit as Fitted, ScaleRef};

use super::Row;
use super::facets::Facets;
use super::layers::Scales;
use super::names::{self, Name, Ranks, Sharing, X};
use super::tracks::Tracks;
use crate::Error;
use crate::columns::{Channel, Columns, GridPanel};
use crate::spec::{Axis, Field, Fit, Limit, Plot, Scale, shared_by};
use crate::valid::valid_limits;

/// A facet: its row and column in the panel, its place in the layout, its scales and ranks.
pub(super) type Facet = ((usize, usize), Cell, Scales, Ranks);

/// The names and the ranks of each scale of a figure, and the scales made so far, by sharing.
pub(super) struct FigureScales {
    names: BTreeMap<Sharing, Vec<Name>>,
    ranks: [BTreeMap<Sharing, Vec<Name>>; 2],
    xs: BTreeMap<Sharing, X>,
    ys: BTreeMap<Sharing, ScaleRef<AnyContinuous>>,
}

impl FigureScales {
    /// Gathers the names on x of each scale in `row`, and the ranks of cells on x and on y.
    pub(super) fn new(
        plot: &Plot,
        columns: &Columns,
        row: &Row,
        all: &[Facets],
    ) -> Result<FigureScales, Error> {
        Ok(FigureScales {
            names: names::gathered(plot, columns, (row, all), (Field::X, false))?,
            ranks: [
                names::gathered(plot, columns, (row, all), (Field::X, true))?,
                names::gathered(plot, columns, (row, all), (Field::Y, true))?,
            ],
            xs: BTreeMap::new(),
            ys: BTreeMap::new(),
        })
    }

    /// Returns each facet of `facets` with its scales, each made in `figure` the first time.
    pub(super) fn scaled(
        &mut self,
        plot: &Plot,
        facets: &Facets,
        (tracks, row): (&Tracks, &Row),
        figure: &mut Figure<'static>,
    ) -> Result<Vec<Facet>, Error> {
        let GridPanel {
            at: place,
            grid_at,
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
        for facet in facets.holding([None, None]) {
            let kx = sharing(plot, facets.panel, Field::X, facet);
            let ky = sharing(plot, facets.panel, Field::Y, facet);
            let ranked = [
                x_ranks.get(&kx),
                y_ranks.get(&ky),
            ]
            .map(|names| names.map(|names| Rc::from(names.as_slice())));
            let x_names = self
                .names
                .get(&kx)
                .cloned();
            if let (Some(_), [Some(_), _]) = (&x_names, &ranked) {
                let why = "cells stand names at their ranks, other marks at even places: give the \
                           cells an x of their own";
                return Err(Error::at(&format!("{place}/x_axis"), why));
            }
            let x = *self
                .xs
                .entry(kx)
                .or_insert_with(|| match x_names {
                    Some(x_names) => names::scale(x_names, figure),
                    None => X::Numbers(fitted(&panel.x_axis, x_limits, figure)),
                });
            let y = *self
                .ys
                .entry(ky)
                .or_insert_with(|| fitted(&panel.y_axis, y_limits, figure));
            scales.push((facet, tracks.cell(*grid_at, facet), (x, y), ranked));
        }
        Ok(scales)
    }

    /// Returns the scales of numbers made so far, those on x and those on y, without those on
    /// which cells stand at the ranks of their names.
    pub(super) fn numbers(&self) -> [Vec<ScaleRef<AnyContinuous>>; 2] {
        let [x_ranks, y_ranks] = &self.ranks;
        let xs = self
            .xs
            .iter()
            .filter_map(|(sharing, x)| match x {
                X::Numbers(x) if !x_ranks.contains_key(sharing) => Some(*x),
                _ => None,
            });
        let ys = self
            .ys
            .iter()
            .filter(|(sharing, _)| !y_ranks.contains_key(*sharing))
            .map(|(_, y)| *y);
        [xs.collect(), ys.collect()]
    }
}

/// Returns the sharing of the scale on `axis` of the facet at `at` of `panel`.
pub(super) fn sharing(
    plot: &Plot,
    panel: &GridPanel,
    axis: Field,
    facet: (usize, usize),
) -> Sharing {
    let (top, own) = match axis {
        Field::X => (plot.sharex, panel.args.sharex),
        _ => (plot.sharey, panel.args.sharey),
    };
    (
        shared_by(top, false, panel.grid_at),
        shared_by(own, true, facet),
    )
}

/// Returns the limits of `axis`, each a number or `read` in `row`; none where they do not rise.
fn limits(
    axis: &Axis,
    read: &[Option<Channel>; 2],
    row: &Row,
) -> Option<[f64; 2]> {
    let limits = axis
        .limits
        .as_ref()?;
    let mut ends = [f64::NAN; 2];
    for ((end, limit), channel) in ends
        .iter_mut()
        .zip(limits)
        .zip(read)
    {
        *end = match limit {
            Limit::Number(number) => *number,
            Limit::Expr(_) => channel
                .as_ref()
                .and_then(|channel| row.value(channel))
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
