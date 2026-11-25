//! The facets of a panel: a column for each value of `facet`, a row for each of `facet_rows`.

use rustd3_figure::Figure;

use super::Row;
use super::tracks::Tracks;
use crate::shapes::{Shape, Split};
use crate::value::Value;

/// The facet keys of a panel, the columns first and then the rows, and their columns.
pub(super) struct Facets<'r> {
    pub split: &'r Split,
    keys: [Key<'r>; 2],
    wrap: Option<usize>,
}

/// One facet key: its values over the whole frame in order, and its column and value here.
struct Key<'r> {
    values: Vec<String>,
    channel: Option<(&'r Shape, &'r Value)>,
}

impl<'r> Facets<'r> {
    /// Reads the facet keys of `split` in `row`, its columns wrapped after `wrap`; else one facet.
    pub(super) fn new(
        split: &'r Split,
        wrap: Option<usize>,
        row: &'r Row,
    ) -> Facets<'r> {
        let key = |shape: &'r Option<Shape>| {
            let channel = shape
                .as_ref()
                .and_then(|shape| {
                    row.value(shape)
                        .map(|value| (shape, value.as_ref()))
                });
            let values = shape
                .as_ref()
                .and_then(|shape| row.key(shape, false))
                .map(|all| {
                    all.leaves()
                        .map(Value::text)
                        .collect()
                })
                .unwrap_or_default();
            Key { values, channel }
        };
        let [columns, rows] = &split.2;
        let keys = [key(columns), key(rows)];
        let wrap = wrap.filter(|_| {
            keys[0]
                .channel
                .is_some()
        });
        Facets { split, keys, wrap }
    }

    /// Returns whether the facets wrap after a count, so that they split a row too.
    pub(super) fn wraps(&self) -> bool {
        self.wrap.is_some()
    }

    /// Returns how many columns and rows of facets the panel splits into, none where it does not.
    pub(super) fn counts(&self) -> [Option<usize>; 2] {
        let counts = self
            .keys
            .each_ref()
            .map(|key| {
                key.channel
                    .map(|_| usize::max(key.values.len(), 1))
            });
        match (self.wrap, counts) {
            (Some(wrap), [Some(count), _]) => [
                Some(wrap.min(count)),
                Some(count.div_ceil(wrap)),
            ],
            _ => counts,
        }
    }

    /// Returns the place of the item at `path` of a layer `depth` deep: none on a deeper key.
    pub(super) fn place(
        &self,
        depth: usize,
        path: &[usize; 2],
    ) -> [Option<usize>; 2] {
        let place = self
            .keys
            .each_ref()
            .map(|key| {
                let (shape, value) = key.channel?;
                let path = path
                    .get(..shape.depth)
                    .filter(|_| shape.depth <= depth)?;
                let text = value
                    .at(path)?
                    .text();
                key.values
                    .iter()
                    .position(|value| *value == text)
            });
        match (self.wrap, place) {
            (Some(wrap), [Some(i), _]) => [Some(i % wrap), Some(i / wrap)],
            _ => place,
        }
    }

    /// Returns the facets of an item at `place`, all if unknown, by their row and column.
    pub(super) fn cells(
        &self,
        [column, row]: [Option<usize>; 2],
    ) -> Vec<(usize, usize)> {
        let [values, rows] = self
            .keys
            .each_ref()
            .map(|key| {
                key.values
                    .len()
                    .max(1)
            });
        let (columns, rows) = match self.wrap {
            Some(wrap) => (wrap.min(values), values.div_ceil(wrap)),
            None => (values, rows),
        };
        let wrap = self.wrap;
        (0..rows)
            .filter(|r| row.is_none_or(|row| row == *r))
            .flat_map(|r| {
                (0..columns)
                    .filter(move |c| column.is_none_or(|column| column == *c))
                    .filter(move |c| wrap.is_none_or(|wrap| r * wrap + c < values))
                    .map(move |c| (r, c))
            })
            .collect()
    }

    /// Makes every facet in `figure` by `tracks`, the top ones titled by column, the last by row.
    pub(super) fn titles(
        &self,
        tracks: &Tracks,
        figure: &mut Figure<'static>,
    ) {
        let [columns, rows] = &self.keys;
        let last = columns
            .values
            .len()
            .saturating_sub(1);
        for (r, c) in self.cells([None, None]) {
            let panel = figure.panel_at(tracks.cell(self.split.1, (r, c)));
            if let Some(wrap) = self.wrap {
                if let Some(title) = columns.title(r * wrap + c) {
                    panel.title(title);
                }
                continue;
            }
            if let (0, Some(title)) = (r, columns.title(c)) {
                panel.title(title);
            }
            if let (true, Some(title)) = (c == last, rows.title(r)) {
                panel.row_title(title);
            }
        }
    }
}

impl Key<'_> {
    /// Returns the title of the facets of value `place`, as seaborn writes it: `case = braking`.
    fn title(
        &self,
        place: usize,
    ) -> Option<String> {
        let (shape, _) = self.channel?;
        let value = self
            .values
            .get(place)?;
        Some(format!("{} = {value}", shape.name))
    }
}
