//! The items of a layer split into marks: by facet and colour, for a line also by series and list.

use std::collections::HashMap;

use super::facets::Facets;
use super::items::Items;
use crate::spec::{Field, Layer, Mark};

/// The items one mark is drawn at, the key of its colour and marker, and its place among facets.
pub(super) struct Group {
    pub key: Option<String>,
    pub shape: Option<String>,
    pub place: [Option<usize>; 2],
    pub paths: Vec<[usize; 2]>,
}

/// Returns the items split into marks: by facet, colour and marker, a line by series and list.
pub(super) fn groups(
    layer: &Layer,
    items: &Items,
    facets: &Facets,
) -> Vec<Group> {
    let line = layer.mark == Mark::Line;
    let ramped = items
        .channels
        .named
        .get(&Field::Hue)
        .is_some_and(|hue| hue.numbers);
    let keyed = !matches!(layer.mark, Mark::Cells) && !(ramped && layer.mark == Mark::Dots);
    let mut groups: Vec<Group> = Vec::new();
    let mut places = HashMap::new();
    for &path in items.paths() {
        let key = keyed
            .then(|| items.text(Field::Hue, &path))
            .flatten();
        let shape = items.text(Field::Shape, &path);
        let place = facets.place(items.channels.depth, &path);
        let series = line.then(|| {
            let [list, _] = path;
            let outer = (items.channels.depth == 2).then_some(list);
            (outer, items.text(Field::Series, &path))
        });
        let at = *places
            .entry((key.clone(), shape.clone(), place, series))
            .or_insert_with(|| {
                groups.push(Group {
                    key,
                    shape,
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
