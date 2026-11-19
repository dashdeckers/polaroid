//! The items of a layer in one figure: the path of each, and the marks they are split into.

use std::collections::HashMap;

use polaroid_core::Refusal;

use super::Row;
use super::panels::Panels;
use crate::spec::Layer;
use crate::value::Value;

/// The items one mark is drawn at, the key of its colour, and its place among the panels.
pub(super) struct Group {
    pub key: Option<String>,
    pub place: [Option<usize>; 2],
    pub paths: Vec<[usize; 2]>,
}

/// A layer's channels in one figure, how deep its positions are, and the path of each item.
pub(super) struct Items<'r> {
    row: &'r Row,
    at: &'r str,
    depth: usize,
    paths: Vec<[usize; 2]>,
}

impl Items<'_> {
    /// Returns the value of the channel `name` of the layer, if it has one.
    fn get(
        &self,
        name: &str,
    ) -> Option<&Value> {
        self.row
            .get(&format!("{}/{name}", self.at))
            .map(|(_, value)| value)
    }

    /// Returns the place in the args of the channel `name` of the layer.
    pub(super) fn place(
        &self,
        name: &str,
    ) -> String {
        format!("{}/{name}", self.at)
    }

    /// Returns the number of the channel `name` at `path`, NaN where there is none.
    pub(super) fn number(
        &self,
        name: &str,
        path: &[usize; 2],
    ) -> f64 {
        self.get(name)
            .and_then(|value| value.at(path.get(..self.depth)?))
            .map_or(f64::NAN, Value::number)
    }

    /// Returns the text of the channel `name` at `path`, if the layer has that channel.
    fn text(
        &self,
        name: &str,
        path: &[usize; 2],
    ) -> Option<String> {
        self.get(name)
            .and_then(|value| value.at(path.get(..self.depth)?))
            .map(Value::text)
    }

    /// Returns what the item at `paths[i]` says under the cursor: each tip's column and value.
    pub(super) fn tip(
        &self,
        count: usize,
        paths: Vec<Option<[usize; 2]>>,
    ) -> Option<impl Fn(usize) -> Vec<(String, String)> + 'static> {
        let tips: Vec<(String, Value)> = (0..count)
            .filter_map(|j| {
                self.row
                    .get(&format!("{}/tip/{j}", self.at))
            })
            .map(|(shape, value)| {
                (
                    shape
                        .name
                        .to_string(),
                    value.clone(),
                )
            })
            .collect();
        let depth = self.depth;
        (count > 0).then_some(move |i: usize| {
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

/// Returns the items of `layer` at `at` in `row`, refusing its or a facet's lists of other lengths.
pub(super) fn items<'r>(
    layer: &Layer,
    at: &'r str,
    row: &'r Row,
) -> Result<Option<Items<'r>>, Refusal> {
    let deepest = layer
        .positions()
        .into_iter()
        .filter_map(|(name, _)| {
            let place = format!("{at}/{name}");
            row.get(&place)
                .map(|channel| (place, channel))
        })
        .rev()
        .max_by_key(|(_, (shape, _))| shape.depth);
    let Some((deepest_at, (deepest, shaped))) = deepest else {
        return Ok(None);
    };
    let own = format!("{at}/");
    let facets = ["/facet", "/facet_rows"]
        .into_iter()
        .filter_map(|place| {
            row.channels
                .get_key_value(place)
        })
        .filter(|(_, (shape, _))| shape.depth <= deepest.depth);
    for (place, (shape, value)) in row
        .channels
        .range(own.clone()..)
        .take_while(|(place, _)| place.starts_with(&own))
        .chain(facets)
    {
        if shape.depth > 0 && value.outline(shape.depth) != shaped.outline(shape.depth) {
            return Err(Refusal::at(
                place,
                format!("this has lists of other lengths than `{deepest_at}`"),
            ));
        }
    }
    Ok(Some(Items {
        row,
        at,
        depth: deepest.depth,
        paths: shaped.paths(deepest.depth),
    }))
}

/// Returns the items split into marks: by panel and colour, for a line also by series and list.
pub(super) fn groups(
    layer: &Layer,
    items: &Items,
    panels: &Panels,
) -> Vec<Group> {
    let line = matches!(layer, Layer::Line(_));
    let keyed = !matches!(layer, Layer::Cells(_));
    let mut groups: Vec<Group> = Vec::new();
    let mut places = HashMap::new();
    for &path in &items.paths {
        let key = keyed
            .then(|| items.text("colour", &path))
            .flatten();
        let place = panels.place(items.depth, &path);
        let series = line.then(|| {
            let outer = (items.depth == 2).then_some(path[0]);
            (outer, items.text("series", &path))
        });
        let at = *places
            .entry((key.clone(), place, series))
            .or_insert_with(|| {
                groups.push(Group {
                    key,
                    place,
                    paths: Vec::new(),
                });
                groups.len() - 1
            });
        if let Some(group) = groups.get_mut(at) {
            group
                .paths
                .push(path);
        }
    }
    groups
}

/// Returns the column of `name` of the first line or dots, else of any layer, for its axis.
pub(super) fn first(
    plot: &crate::spec::Plot,
    row: &Row,
    name: &str,
) -> Option<String> {
    let data = |layer: &Layer| matches!(layer, Layer::Line(_) | Layer::Dots(_));
    let places = plot
        .layers
        .iter()
        .enumerate();
    let (data, other): (Vec<_>, Vec<_>) = places.partition(|(_, layer)| data(layer));
    data.into_iter()
        .chain(other)
        .find_map(|(i, _)| row.get(&format!("/layers/{i}/{name}")))
        .map(|(shape, _)| {
            shape
                .name
                .to_string()
        })
}
