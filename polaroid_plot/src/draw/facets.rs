//! The facets of a panel: a column for each value of `facet`, a row for each of `facet_rows`.

use rustd3_figure::Figure;

use super::Row;
use crate::shapes::{Shape, Shapes};
use crate::value::Value;

/// The facet keys of a figure, the columns first and then the rows.
pub(super) struct Facets<'r> {
    keys: [Key<'r>; 2],
}

/// One facet key: its values over the whole frame in order, and its column and value here.
struct Key<'r> {
    values: Vec<String>,
    channel: Option<(&'r Shape, &'r Value)>,
}

impl<'r> Facets<'r> {
    /// Reads the facet keys of `shapes` in `row`; without them the panel is one facet.
    pub(super) fn new(
        shapes: &'r Shapes,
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
        let [columns, rows] = &shapes.facets;
        Facets {
            keys: [key(columns), key(rows)],
        }
    }

    /// Returns the place of the item at `path` of a layer `depth` deep: none on a deeper key.
    pub(super) fn place(
        &self,
        depth: usize,
        path: &[usize; 2],
    ) -> [Option<usize>; 2] {
        self.keys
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
            })
    }

    /// Returns the cells of an item at `place`, all if unknown, from the panel at `top`, `left`.
    pub(super) fn cells(
        &self,
        [column, row]: [Option<usize>; 2],
        (top, left): (usize, usize),
    ) -> Vec<(usize, usize)> {
        let [columns, rows] = self
            .keys
            .each_ref()
            .map(|key| {
                key.values
                    .len()
                    .max(1)
            });
        (0..rows)
            .filter(|r| row.is_none_or(|row| row == *r))
            .flat_map(|r| {
                (0..columns)
                    .filter(move |c| column.is_none_or(|column| column == *c))
                    .map(move |c| (top + r, left + c))
            })
            .collect()
    }

    /// Makes every facet of `figure`, the top ones titled with their column, the last with its row.
    pub(super) fn titles(
        &self,
        figure: &mut Figure<'static>,
    ) {
        let [columns, rows] = &self.keys;
        let last = columns
            .values
            .len()
            .saturating_sub(1);
        for (r, c) in self.cells([None, None], (0, 0)) {
            let panel = figure.panel(r, c);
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
