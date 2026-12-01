//! The items of a layer split into marks: by facet, hue and shape, a line also by series and list.

use std::collections::HashMap;

use super::facets::Facets;
use super::items::Items;
use crate::spec::{Field, Layer, Mark};

/// The items one mark is drawn at, the texts of its hue and shape, and its place among facets.
pub(super) struct Group {
    pub hue: Option<String>,
    pub shape: Option<String>,
    pub place: [Option<usize>; 2],
    pub paths: Vec<[usize; 2]>,
}

/// Returns the items split into marks: by facet, hue and shape, a line also by series and list.
pub(super) fn groups(
    layer: &Layer,
    items: &Items,
    facets: &Facets,
) -> Vec<Group> {
    let line = layer.mark == Mark::Line;
    let hue_numbers = items
        .channels
        .fields
        .get(&Field::Hue)
        .is_some_and(|hue| hue.of_numbers);
    let by_hue = !matches!(layer.mark, Mark::Cells) && !(hue_numbers && layer.mark == Mark::Dots);
    let mut groups: Vec<Group> = Vec::new();
    let mut places = HashMap::new();
    for &path in items.paths() {
        let hue = by_hue
            .then(|| items.written(Field::Hue, &path))
            .flatten();
        let shape = items.written(Field::Shape, &path);
        let place = facets.place(items.channels.depth, &path);
        let series = line.then(|| {
            let [list, _] = path;
            let outer = (items.channels.depth == 2).then_some(list);
            (outer, items.written(Field::Series, &path))
        });
        let index = *places
            .entry((hue.clone(), shape.clone(), place, series))
            .or_insert_with(|| {
                groups.push(Group {
                    hue,
                    shape,
                    place,
                    paths: Vec::new(),
                });
                groups.len() - 1
            });
        if let Some(group) = groups.get_mut(index) {
            group
                .paths
                .push(path);
        }
    }
    groups
}
