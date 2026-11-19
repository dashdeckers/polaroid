//! The items of a layer in one figure: the path of each, and the marks they are split into.

use std::sync::Arc;

use polaroid_core::Refusal;

use super::Row;
use crate::shapes::{Channels, Shapes};
use crate::spec::{Layer, Plot};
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

    /// Returns the place in the args of the channel `name` of the layer.
    pub(super) fn place(
        &self,
        name: &str,
    ) -> String {
        format!("{}/{name}", self.channels.at)
    }

    /// Returns the value of the channel `name` at `path`, if the layer has that channel.
    fn at(
        &self,
        name: &str,
        path: &[usize; 2],
    ) -> Option<&Value> {
        let shape = self
            .channels
            .get(name)?;
        self.row
            .value(shape)?
            .at(path.get(..self.channels.depth)?)
    }

    /// Returns the number of the channel `name` at `path`, NaN where there is none.
    pub(super) fn number(
        &self,
        name: &str,
        path: &[usize; 2],
    ) -> f64 {
        self.at(name, path)
            .map_or(f64::NAN, Value::number)
    }

    /// Returns the text of the channel `name` at `path`, if the layer has that channel.
    pub(super) fn text(
        &self,
        name: &str,
        path: &[usize; 2],
    ) -> Option<String> {
        self.at(name, path)
            .map(Value::text)
    }

    /// Returns what the item at `paths[i]` says under the cursor: each tip's column and value.
    pub(super) fn tip(
        &self,
        paths: Vec<Option<[usize; 2]>>,
    ) -> Option<impl Fn(usize) -> Vec<(String, String)> + 'static> {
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

/// Returns the items of `channels` in `row`, refusing its or a facet's lists of other lengths.
pub(super) fn items<'r>(
    shapes: &'r Shapes,
    channels: &'r Channels,
    row: &'r Row,
) -> Result<Option<Items<'r>>, Refusal> {
    let deepest = format!("{}/{}", channels.at, channels.deepest);
    let Some(shaped) = channels
        .get(channels.deepest)
        .and_then(|shape| row.value(shape))
    else {
        return Ok(None);
    };
    let own = channels
        .each()
        .into_iter()
        .map(|(name, shape)| (format!("{}/{name}", channels.at), shape));
    let facets = ["/facet", "/facet_rows"]
        .into_iter()
        .zip(&shapes.facets)
        .filter_map(|(at, facet)| {
            facet
                .as_ref()
                .map(|facet| (at.to_owned(), facet))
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

/// Returns the column of `name` of the first line or dots, else of any layer, for its axis.
pub(super) fn first(
    plot: &Plot,
    shapes: &Shapes,
    name: &str,
) -> Option<String> {
    let data = |(layer, _): &(&Layer, &Channels)| matches!(layer, Layer::Line(_) | Layer::Dots(_));
    let (data, other): (Vec<_>, Vec<_>) = plot
        .layers
        .iter()
        .zip(&shapes.layers)
        .partition(data);
    data.into_iter()
        .chain(other)
        .find_map(|(_, channels)| channels.get(name))
        .map(|shape| {
            shape
                .name
                .to_string()
        })
}
