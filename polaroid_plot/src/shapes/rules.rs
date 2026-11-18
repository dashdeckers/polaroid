//! The rule of depth and the kinds of values each channel takes, judged on the columns alone.

use polaroid_core::Refusal;

use super::{Shape, Shapes};
use crate::spec::{Layer, Plot};

/// The words for a value of each depth, as a refusal writes them.
const DEPTHS: [&str; 3] = [
    "one value",
    "a list",
    "a list of lists",
];

/// Refuses a channel too deep or of the wrong kind, and notes the columns of each `colour`.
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
            if shape.numbers {
                return Err(Refusal::at(place, "a colour of numbers waits for `ramp`"));
            }
            let key = (shape.name.clone(), shape.depth);
            if !shapes
                .keys
                .contains(&key)
            {
                shapes
                    .keys
                    .push(key);
            }
        }
    }
    Ok(())
}
