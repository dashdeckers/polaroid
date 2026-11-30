//! The items of a layer in one figure: the path of each, and the marks they are split into.

use std::sync::Arc;

use polaroid_core::Refusal;
use zink_figure::axis::Nested;

use super::Row;
use super::names::Name;
use crate::shapes::{Channels, GridPanel};
use crate::spec::Field;
use crate::value::Value;

/// The column and the value in one figure of each tip of a layer, read once for all its marks.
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

    /// Returns the place in the args of the channel `field` of the layer.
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
        let shape = self
            .channels
            .named
            .get(&field)?;
        self.row
            .value(shape)?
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
            .named
            .iter()
            .filter(|(field, _)| field.position())
            .all(|(field, shape)| match shape.numbers {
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
                    .named
                    .contains_key(group)
            }) {
            Some(group) => self.named(group, path)?,
            None => String::new(),
        };
        Some(Nested(group, self.named(axis, path)?))
    }

    /// Returns the text of the channel `field` at `path`, none where it is null or missing.
    pub(super) fn named(
        &self,
        field: Field,
        path: &[usize; 2],
    ) -> Option<String> {
        self.at(field, path)
            .filter(|value| **value != Value::Null)
            .map(Value::text)
    }

    /// Returns the text of the channel `field` at `path`, if the layer has that channel.
    pub(super) fn text(
        &self,
        field: Field,
        path: &[usize; 2],
    ) -> Option<String> {
        self.at(field, path)
            .map(Value::text)
    }

    /// Returns what the item at `paths[i]` says under the cursor: each tip's column and value.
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
                        .map(Value::text);
                    (name.clone(), text.unwrap_or_default())
                })
                .collect()
        })
    }
}

/// Returns the items of `channels` in `row`, refusing its or its panel's facet's other lengths.
pub(super) fn items<'r>(
    GridPanel { at, facets, .. }: &GridPanel,
    channels: &'r Channels,
    row: &'r Row,
) -> Result<Option<Items<'r>>, Refusal> {
    let deepest = format!("{}/{}", channels.at, channels.deepest);
    let Some(shaped) = channels
        .named
        .get(&channels.deepest)
        .and_then(|shape| row.value(shape))
    else {
        return Ok(None);
    };
    let own = channels.places();
    let facets = ["facet", "facet_rows"]
        .into_iter()
        .zip(facets)
        .filter_map(|(name, facet)| {
            facet
                .as_ref()
                .map(|facet| (format!("{at}/{name}"), facet))
        })
        .filter(|(_, facet)| facet.depth <= channels.depth);
    for (place, shape) in own.chain(facets) {
        let outline = row
            .value(shape)
            .map(|value| value.outline(shape.depth));
        if shape.depth > 0 && outline != Some(shaped.outline(shape.depth)) {
            return Err(Refusal::at(
                &place,
                format!("this has lists of other lengths than `{deepest}`"),
            ));
        }
    }
    let tips = channels
        .tips
        .iter()
        .filter_map(|shape| {
            row.value(shape)
                .map(|value| {
                    (
                        shape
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
        paths: shaped.paths(channels.depth),
        tips,
    }))
}
