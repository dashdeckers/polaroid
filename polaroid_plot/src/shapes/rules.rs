//! The rule of depth and the kinds of values each channel takes, judged on the columns alone.

use polaroid_core::Refusal;
use polars::prelude::PlSmallStr;

use super::{Shape, Shapes};
use crate::spec::{Layer, Plot};

/// The words for a value of each depth, as a refusal writes them.
const DEPTHS: [&str; 3] = [
    "one value",
    "a list",
    "a list of lists",
];

/// Refuses a channel too deep or of the wrong kind, and notes the columns of each key.
pub(super) fn follows(
    plot: &Plot,
    shapes: &mut Shapes,
) -> Result<(), Refusal> {
    if let Some(title) = shapes
        .channels
        .get("/title")
        && title.depth > 0
    {
        return Err(Refusal::at(
            "/title",
            "a title is one value per figure: in groups, take one, such as with `first()`",
        ));
    }
    let mut deepest_layer = 0;
    for (i, layer) in plot
        .layers
        .iter()
        .enumerate()
    {
        let at = format!("/layers/{i}/");
        let own: Vec<(&String, &Shape)> = shapes
            .channels
            .iter()
            .filter(|(place, _)| place.starts_with(&at))
            .collect();
        let positions: Vec<(&String, &Shape)> = layer
            .positions()
            .into_iter()
            .filter_map(|(name, _)| {
                own.iter()
                    .find(|(place, _)| **place == format!("{at}{name}"))
                    .copied()
            })
            .collect();
        let deepest = positions
            .iter()
            .rev()
            .max_by_key(|(_, shape)| shape.depth);
        let Some((deepest_at, deepest)) = deepest else {
            continue;
        };
        let words = DEPTHS
            .get(deepest.depth)
            .ok_or_else(|| {
                Refusal::at(
                    deepest_at,
                    "a mark takes one value, a list, or a list of lists",
                )
            })?;
        deepest_layer = deepest_layer.max(deepest.depth);
        if matches!(layer, Layer::Cells(_)) && deepest.depth != 1 {
            return Err(Refusal::at(
                deepest_at,
                format!("cells are a list of points, a grid to a figure, and this gives {words}"),
            ));
        }
        if matches!(layer, Layer::Line(_)) && deepest.depth == 0 {
            return Err(Refusal::at(
                deepest_at,
                "a line runs through a list of points, and this is one value per figure",
            ));
        }
        for (place, shape) in &positions {
            if !shape.numbers {
                return Err(Refusal::at(place, "a position is a number"));
            }
        }
        for (place, shape) in &own {
            if shape.depth > deepest.depth {
                let deeper = DEPTHS
                    .get(shape.depth)
                    .unwrap_or(&"lists of lists");
                return Err(Refusal::at(
                    place,
                    format!("this gives {deeper}, deeper than the positions, which give {words}"),
                ));
            }
        }
        let colour = own
            .iter()
            .find(|(place, _)| **place == format!("{at}colour"));
        if let Some((place, shape)) = colour {
            let cells = matches!(layer, Layer::Cells(_));
            if shape.numbers != cells {
                let why = match cells {
                    true => "the colour of cells is a number, along the ramp",
                    false => "a colour of numbers is for cells alone, so far",
                };
                return Err(Refusal::at(place, why));
            }
            note(&mut shapes.keys, (shape.name.clone(), shape.depth));
        }
    }
    for at in ["/facet", "/facet_rows"] {
        let Some(facet) = shapes
            .channels
            .get(at)
        else {
            continue;
        };
        if facet.depth > deepest_layer {
            return Err(Refusal::at(
                at,
                "this is deeper than the positions of every layer, so no mark is in one panel",
            ));
        }
        note(&mut shapes.keys, (facet.name.clone(), facet.depth));
    }
    Ok(())
}

/// Notes `key` as a key whose values over the whole frame are gathered, once.
fn note(
    keys: &mut Vec<(PlSmallStr, usize)>,
    key: (PlSmallStr, usize),
) {
    if !keys.contains(&key) {
        keys.push(key);
    }
}
