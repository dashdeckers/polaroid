//! The rule of depth and the kinds of values each channel takes, judged on the columns alone.

use polaroid_core::Refusal;
use polars::prelude::PlSmallStr;

use super::{Channels, Shapes};
use crate::spec::{Layer, Plot};

/// The words for a value of each depth, as a refusal writes them.
const DEPTHS: [&str; 3] = [
    "one value",
    "a list",
    "a list of lists",
];

/// Refuses a channel too deep or of the wrong kind, notes each layer's depth and each key.
pub(super) fn follows(
    plot: &Plot,
    shapes: &mut Shapes,
) -> Result<(), Refusal> {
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
    let mut keys = Vec::new();
    for (mark, layer) in plot
        .layers
        .iter()
        .zip(&mut shapes.layers)
    {
        layered(mark, layer, &mut keys)?;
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
        note(&mut keys, (facet.name.clone(), facet.depth));
    }
    shapes.keys = keys;
    Ok(())
}

/// Refuses a channel of `layer` of `mark` too deep or of the wrong kind; notes its depth and key.
fn layered(
    mark: &Layer,
    layer: &mut Channels,
    keys: &mut Vec<(PlSmallStr, usize)>,
) -> Result<(), Refusal> {
    let place = |name: &str| format!("{}/{name}", layer.at);
    let Some((deepest, depth)) = layer
        .positions
        .iter()
        .rev()
        .max_by_key(|(_, shape)| shape.depth)
        .map(|(name, shape)| (*name, shape.depth))
    else {
        return Ok(());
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
    for (name, shape) in &layer.positions {
        if !shape.numbers {
            return Err(Refusal::at(&place(name), "a position is a number"));
        }
    }
    for (name, shape) in layer.each() {
        if shape.depth > depth {
            let deeper = DEPTHS
                .get(shape.depth)
                .unwrap_or(&"lists of lists");
            return Err(Refusal::at(
                &place(&name),
                format!("this gives {deeper}, deeper than the positions, which give {words}"),
            ));
        }
    }
    if let Some(colour) = &layer.colour {
        if colour.numbers != cells {
            let why = match cells {
                true => "the colour of cells is a number, along the ramp",
                false => "a colour of numbers is for cells alone, so far",
            };
            return Err(Refusal::at(&place("colour"), why));
        }
        note(keys, (colour.name.clone(), colour.depth));
    }
    layer.depth = depth;
    layer.deepest = deepest;
    Ok(())
}

/// Notes `key` as a key whose values over the whole frame are kept, once.
fn note(
    keys: &mut Vec<(PlSmallStr, usize)>,
    key: (PlSmallStr, usize),
) {
    if !keys.contains(&key) {
        keys.push(key);
    }
}
