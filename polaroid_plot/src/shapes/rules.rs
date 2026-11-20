//! The rule of depth and the kinds of values each channel takes, judged on the columns alone.

use std::collections::BTreeMap;

use polaroid_core::Refusal;

use super::{Channels, Key, Shape, Shapes};
use crate::spec::Layer;

/// The words for a value of each depth, as a refusal writes them.
const DEPTHS: [&str; 3] = [
    "one value",
    "a list",
    "a list of lists",
];

/// Refuses a title of more than one value and a facet deeper than every layer; notes the facets.
pub(super) fn follows(mut shapes: Shapes) -> Result<Shapes, Refusal> {
    if shapes
        .title
        .as_ref()
        .is_some_and(|title| title.depth > 0)
    {
        return Err(Refusal::at(
            "/title",
            "a title is one value per figure: in groups, take one, such as with `first()`",
        ));
    }
    let deepest = shapes
        .layers
        .iter()
        .map(|layer| layer.depth)
        .max()
        .unwrap_or_default();
    for (at, facet) in ["/facet", "/facet_rows"]
        .into_iter()
        .zip(&shapes.facets)
    {
        let Some(facet) = facet else {
            continue;
        };
        if facet.depth > deepest {
            return Err(Refusal::at(
                at,
                "this is deeper than the positions of every layer, so no mark is in one panel",
            ));
        }
        note(&mut shapes.keys, facet, false);
    }
    Ok(shapes)
}

/// Returns the channels of `mark` at `at` in `cell`, refused if too deep or wrong; notes its hue.
pub(super) fn layered(
    mark: &Layer,
    (at, cell): (String, (usize, usize)),
    named: BTreeMap<&'static str, Shape>,
    tips: Vec<Shape>,
    keys: &mut Vec<Key>,
) -> Result<Channels, Refusal> {
    let place = |name: &str| format!("{at}/{name}");
    let positions: Vec<(&'static str, &Shape)> = mark
        .positions()
        .into_iter()
        .filter_map(|(name, _)| Some((name, named.get(name)?)))
        .collect();
    let Some((deepest, depth)) = positions
        .iter()
        .rev()
        .max_by_key(|(_, shape)| shape.depth)
        .map(|(name, shape)| (*name, shape.depth))
    else {
        return Err(Refusal::at(&at, "a layer has a position"));
    };
    let words = DEPTHS
        .get(depth)
        .ok_or_else(|| {
            Refusal::at(
                &place(deepest),
                "a mark takes one value, a list, or a list of lists",
            )
        })?;
    let cells = matches!(mark, Layer::Cells(_));
    if cells && depth != 1 {
        return Err(Refusal::at(
            &place(deepest),
            format!("cells are a list of points, a grid to a figure, and this gives {words}"),
        ));
    }
    if matches!(mark, Layer::Line(_)) && depth == 0 {
        return Err(Refusal::at(
            &place(deepest),
            "a line runs through a list of points, and this is one value per figure",
        ));
    }
    if let Some((name, _)) = positions
        .iter()
        .find(|(_, shape)| !shape.numbers)
    {
        return Err(Refusal::at(&place(name), "a position is a number"));
    }
    if let Some(hue) = named.get("hue") {
        if hue.numbers != cells {
            let why = match cells {
                true => "the hue of cells is a number, along the ramp",
                false => "a hue of numbers is for cells alone, so far",
            };
            return Err(Refusal::at(&place("hue"), why));
        }
        note(keys, hue, cells);
    }
    let channels = Channels {
        at,
        cell,
        named,
        tips,
        depth,
        deepest,
    };
    if let Some((place, shape)) = channels
        .places()
        .find(|(_, shape)| shape.depth > depth)
    {
        let deeper = DEPTHS
            .get(shape.depth)
            .unwrap_or(&"lists of lists");
        return Err(Refusal::at(
            &place,
            format!("this gives {deeper}, deeper than the positions, which give {words}"),
        ));
    }
    Ok(channels)
}

/// Notes the key of `shape`, its values or its two `ends`, once.
fn note(
    keys: &mut Vec<Key>,
    shape: &Shape,
    ends: bool,
) {
    let key = Key {
        name: shape.name.clone(),
        depth: shape.depth,
        ends,
    };
    if !keys.contains(&key) {
        keys.push(key);
    }
}
