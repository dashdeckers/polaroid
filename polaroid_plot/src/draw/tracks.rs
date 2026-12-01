//! The tracks of the grid: each column and row of `panels`, split by the facets of its panels.

use std::collections::BTreeMap;

use polaroid_core::Refusal;
use zink_figure::layout::{Cell, Grid};

use super::facets::Facets;
use crate::columns::GridPanel;
use crate::spec::Plot;

/// The first track and the count of tracks of each column and row, and what each panel splits.
pub(super) struct Tracks {
    columns: Vec<(usize, usize)>,
    rows: Vec<(usize, usize)>,
    splits: BTreeMap<(usize, usize), [bool; 2]>,
}

impl Tracks {
    /// Splits each column and row of `plot` by its panels' facets; refuses two counts in one.
    pub(super) fn new(
        plot: &Plot,
        all: &[Facets],
    ) -> Result<Tracks, Refusal> {
        let mut counts: [Vec<Option<(&str, usize)>>; 2] = [
            plot.widest(),
            plot.panels.len(),
        ]
        .map(|count| vec![None; count.max(1)]);
        let mut splits = BTreeMap::new();
        for facets in all {
            let GridPanel {
                at: place,
                grid_at: (r, c),
                ..
            } = facets.panel;
            let found = facets.counts();
            splits.insert((*r, *c), found.map(|count| count.is_some()));
            let names = [
                (*c, "facet", "column"),
                (*r, "facet_rows", "row"),
            ];
            for ((line, count), (i, name, track)) in counts
                .iter_mut()
                .zip(found)
                .zip(names)
            {
                let (Some(count), Some(kept)) = (count, line.get_mut(i)) else {
                    continue;
                };
                if let Some((first, other)) = (*kept).filter(|(_, other)| *other != count) {
                    if facets.wraps() {
                        let why = format!(
                            "this wraps into {count} {track}s and {first} into {other}: give the \
                             panels of a {track} the same `col_wrap`"
                        );
                        return Err(Refusal::at(&format!("{place}/col_wrap"), why));
                    }
                    let why = format!(
                        "this splits its {track} into {count} and {first} into {other}: facet \
                         both by one key"
                    );
                    return Err(Refusal::at(&format!("{place}/{name}"), why));
                }
                *kept = Some((place.as_str(), count));
            }
        }
        let starts = |line: Vec<Option<(&str, usize)>>| {
            line.into_iter()
                .scan(0, |start, kept| {
                    let count = kept.map_or(1, |(_, count)| count);
                    *start += count;
                    Some((*start - count, count))
                })
                .collect()
        };
        let [columns, rows] = counts.map(starts);
        Ok(Tracks {
            columns,
            rows,
            splits,
        })
    }

    /// Returns the cell of facet (`row`, `column`) of the panel at (`r`, `c`), whole if unsplit.
    pub(super) fn cell(
        &self,
        (r, c): (usize, usize),
        (row, column): (usize, usize),
    ) -> Cell {
        let [across, down] = self
            .splits
            .get(&(r, c))
            .copied()
            .unwrap_or_default();
        let line = |tracks: &[(usize, usize)], i: usize, split: bool, at: usize| {
            let (first, count) = tracks
                .get(i)
                .copied()
                .unwrap_or((i, 1));
            if split {
                (first + at, 1)
            } else {
                (first, count)
            }
        };
        let (top, rows) = line(&self.rows, r, down, row);
        let (left, columns) = line(&self.columns, c, across, column);
        Cell::new(top, left).span(rows, columns)
    }

    /// Returns the grid: each column's and row's ratio, else 1, split evenly over its tracks.
    pub(super) fn grid(
        &self,
        plot: &Plot,
    ) -> Grid {
        let weights = |tracks: &[(usize, usize)], ratios: &Option<Vec<f64>>| -> Vec<f64> {
            let ratio = |i: usize| {
                ratios
                    .as_ref()
                    .and_then(|ratios| ratios.get(i))
                    .map_or(1.0, |ratio| *ratio)
            };
            tracks
                .iter()
                .enumerate()
                .flat_map(|(i, (_, count))| vec![ratio(i) / *count as f64; *count])
                .collect()
        };
        Grid::new()
            .rows(weights(&self.rows, &plot.height_ratios))
            .cols(weights(&self.columns, &plot.width_ratios))
    }
}
