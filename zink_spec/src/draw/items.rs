//! The items of a layer in one figure: the path of each, and the values of its channels.

use std::sync::Arc;

use zink_figure::axis::Nested;

use super::Row;
use super::names::Name;
use crate::Error;
use crate::columns::{Channels, GridPanel};
use crate::spec::Field;
use crate::value::Value;

/// The column and the value in one figure of what an item of a layer says, read once.
type Tips = Arc<[(String, Arc<Value>)]>;

/// A layer's channels in one figure, the path of each item, and its tips.
pub(super) struct Items<'r> {
    row: &'r Row,
    pub channels: &'r Channels,
    paths: Vec<[usize; 2]>,
    tips: Tips,
}

impl Items<'_> {
    /// Returns the path of each item, in reading order.
    pub(super) fn paths(&self) -> &[[usize; 2]] {
        &self.paths
    }

    /// Returns the place in the spec of the channel `field` of the layer.
    pub(super) fn place(
        &self,
        field: Field,
    ) -> String {
        format!("{}/{field}", self.channels.at)
    }

    /// Returns the value of the channel `field` at `path`, if the layer has that channel.
    fn at(
        &self,
        field: Field,
        path: &[usize; 2],
    ) -> Option<&Value> {
        let channel = self
            .channels
            .fields
            .get(&field)?;
        self.row
            .value(channel)?
            .at(path.get(..self.channels.depth)?)
    }

    /// Returns the number of the channel `field` at `path`, NaN where there is none.
    pub(super) fn number(
        &self,
        field: Field,
        path: &[usize; 2],
    ) -> f64 {
        self.at(field, path)
            .map_or(f64::NAN, Value::number)
    }

    /// Returns whether the item at `path` is drawn: each of its positions a number or a name.
    pub(super) fn placed(
        &self,
        path: &[usize; 2],
    ) -> bool {
        self.channels
            .fields
            .iter()
            .filter(|(field, _)| field.position())
            .all(|(field, channel)| match channel.of_numbers {
                true => self
                    .number(*field, path)
                    .is_finite(),
                false => self
                    .name(*field, path)
                    .is_some(),
            })
    }

    /// Returns the name on `axis` of the item at `path` after its group; none where either is null.
    pub(super) fn name(
        &self,
        axis: Field,
        path: &[usize; 2],
    ) -> Option<Name> {
        let group = match axis
            .group()
            .filter(|group| {
                self.channels
                    .fields
                    .contains_key(group)
            }) {
            Some(group) => self.text(group, path)?,
            None => String::new(),
        };
        Some(Nested(group, self.text(axis, path)?))
    }

    /// Returns the text of the channel `field` at `path`, none where it is null or missing.
    pub(super) fn text(
        &self,
        field: Field,
        path: &[usize; 2],
    ) -> Option<String> {
        self.at(field, path)
            .filter(|value| **value != Value::Null)
            .map(Value::text)
    }

    /// Returns the text of the channel `field` at `path`, a null written out; none if missing.
    pub(super) fn written(
        &self,
        field: Field,
        path: &[usize; 2],
    ) -> Option<String> {
        self.at(field, path)
            .map(Value::text)
    }

    /// Returns what the item at `paths[i]` says under the cursor: the column and the value of
    /// each tip, after those of its positions in a plot with `hover`. A number is said to six
    /// digits, and its whole part whole.
    pub(super) fn tip(
        &self,
        paths: &[impl Into<Option<[usize; 2]>> + Copy],
    ) -> Option<impl Fn(usize) -> Vec<(String, String)> + 'static> {
        let paths: Vec<Option<[usize; 2]>> = paths
            .iter()
            .map(|&path| path.into())
            .collect();
        let tips = Arc::clone(&self.tips);
        let depth = self.channels.depth;
        (!tips.is_empty()).then_some(move |i: usize| {
            let Some(path) = paths
                .get(i)
                .copied()
                .flatten()
            else {
                return Vec::new();
            };
            tips.iter()
                .map(|(name, value)| {
                    let text = path
                        .get(..depth)
                        .and_then(|path| value.at(path))
                        .map(|value| match value {
                            Value::Number(number) if number.abs() >= 1e5 => number
                                .round()
                                .to_string(),
                            // Rust rounds to a count of digits only as it writes an exponent
                            Value::Number(number) => format!("{number:.5e}")
                                .parse()
                                .unwrap_or(*number)
                                .to_string(),
                            value => value.text(),
                        });
                    (name.clone(), text.unwrap_or_default())
                })
                .collect()
        })
    }
}

/// Returns the items of `channels` in `row`; refuses lists of other lengths than the deepest's.
pub(super) fn items<'r>(
    GridPanel { at, keys, .. }: &GridPanel,
    channels: &'r Channels,
    row: &'r Row,
) -> Result<Option<Items<'r>>, Error> {
    let deepest = format!("{}/{}", channels.at, channels.deepest);
    let Some(deepest_value) = channels
        .fields
        .get(&channels.deepest)
        .and_then(|channel| row.value(channel))
    else {
        return Ok(None);
    };
    let own = channels.places();
    let facets = ["facet", "facet_rows"]
        .into_iter()
        .zip(keys)
        .filter_map(|(name, facet)| {
            facet
                .as_ref()
                .map(|facet| (format!("{at}/{name}"), facet))
        })
        .filter(|(_, facet)| facet.depth <= channels.depth);
    for (place, channel) in own.chain(facets) {
        let outline = row
            .value(channel)
            .map(|value| value.outline(channel.depth));
        if channel.depth > 0 && outline != Some(deepest_value.outline(channel.depth)) {
            return Err(Error::at(
                &place,
                format!("this has lists of other lengths than `{deepest}`"),
            ));
        }
    }
    let tips = channels
        .fields
        .iter()
        .filter(|(field, _)| channels.says_places && field.position())
        .map(|(_, channel)| channel)
        .chain(&channels.tips)
        .filter_map(|channel| {
            row.value(channel)
                .map(|value| {
                    (
                        channel
                            .name
                            .to_string(),
                        Arc::clone(value),
                    )
                })
        })
        .collect();
    Ok(Some(Items {
        row,
        channels,
        paths: deepest_value.paths(channels.depth),
        tips,
    }))
}
