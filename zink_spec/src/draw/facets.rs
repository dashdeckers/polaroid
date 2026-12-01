//! The facets of a panel: a column for each value of `facet`, a row for each of `facet_rows`.

use zink_figure::Figure;

use super::Row;
use super::tracks::Tracks;
use crate::columns::{Channel, GridPanel};
use crate::value::Value;

/// The facets of a panel in one figure: the keys `facet` and `facet_rows`, and the wrap.
pub(super) struct Facets<'r> {
    pub panel: &'r GridPanel,
    keys: [Key<'r>; 2],
    wrap: Option<usize>,
}

/// One facet key: its values over the whole frame in order, and its channel and value here.
struct Key<'r> {
    values: Vec<String>,
    channel: Option<(&'r Channel, &'r Value)>,
}

impl<'r> Facets<'r> {
    /// Reads the facet keys of `panel` in `row`, its columns wrapped by `col_wrap`; else one facet.
    pub(super) fn new(
        panel: &'r GridPanel,
        row: &'r Row,
    ) -> Facets<'r> {
        let key = |facet: &'r Option<Channel>| {
            let channel = facet
                .as_ref()
                .and_then(|channel| {
                    row.value(channel)
                        .map(|value| (channel, value.as_ref()))
                });
            let values = facet
                .as_ref()
                .and_then(|channel| row.kept(channel, false))
                .map(|all| {
                    all.leaves()
                        .map(Value::text)
                        .collect()
                })
                .unwrap_or_default();
            Key { values, channel }
        };
        let [across, down] = &panel.keys;
        let [across, down] = [key(across), key(down)];
        let wrap = panel
            .args
            .col_wrap
            .filter(|_| {
                across
                    .channel
                    .is_some()
            });
        let keys = [across, down];
        Facets { panel, keys, wrap }
    }

    /// Returns whether the facets wrap after a count, so that they split a row too.
    pub(super) fn wraps(&self) -> bool {
        self.wrap.is_some()
    }

    /// Returns how many values each facet key has, none where the panel has no such key.
    fn sizes(&self) -> [Option<usize>; 2] {
        self.keys
            .each_ref()
            .map(|key| {
                key.channel
                    .map(|_| usize::max(key.values.len(), 1))
            })
    }

    /// Returns how many columns and rows of facets the panel splits into, none where it does not.
    pub(super) fn counts(&self) -> [Option<usize>; 2] {
        let counts = self.sizes();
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
                let (channel, value) = key.channel?;
                let path = path
                    .get(..channel.depth)
                    .filter(|_| channel.depth <= depth)?;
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

    /// Returns the facets an item at `place` is in, by their row and column; all where unknown.
    pub(super) fn holding(
        &self,
        [column, row]: [Option<usize>; 2],
    ) -> Vec<(usize, usize)> {
        let [columns, rows] = self
            .counts()
            .map(|count| count.unwrap_or(1));
        let [values, _] = self.sizes();
        let values = values.unwrap_or(1);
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
        for (r, c) in self.holding([None, None]) {
            let panel = figure.panel_at(tracks.cell(self.panel.grid_at, (r, c)));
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
        let (channel, _) = self.channel?;
        let value = self
            .values
            .get(place)?;
        Some(format!("{} = {value}", channel.name))
    }
}
