//! The items of a layer split into marks: by facet and colour, for a line also by series and list.

use std::collections::HashMap;

use super::facets::Facets;
use super::items::Items;
use crate::spec::Layer;

/// The items one mark is drawn at, the key of its colour, and its place among the facets.
pub(super) struct Group {
    pub key: Option<String>,
    pub place: [Option<usize>; 2],
    pub paths: Vec<[usize; 2]>,
}

/// Returns the items split into marks: by facet and colour, for a line also by series and list.
pub(super) fn groups(
    layer: &Layer,
    items: &Items,
    facets: &Facets,
) -> Vec<Group> {
    let line = matches!(layer, Layer::Line(_));
    let keyed = !matches!(layer, Layer::Cells(_));
    let mut groups: Vec<Group> = Vec::new();
    let mut places = HashMap::new();
    for &path in items.paths() {
        let key = keyed
            .then(|| items.text("hue", &path))
            .flatten();
        let place = facets.place(items.channels.depth, &path);
        let series = line.then(|| {
            let [list, _] = path;
            let outer = (items.channels.depth == 2).then_some(list);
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
