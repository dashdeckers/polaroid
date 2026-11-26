//! The rule of depth and the kinds of values each channel takes, judged on the columns alone.

use std::collections::BTreeMap;

use polaroid_core::Refusal;

use super::{Channels, Key, Shape, Shapes};
use crate::spec::{Layer, Mark};

/// The words for a value of each depth, as a refusal writes them.
const DEPTHS: [&str; 3] = [
    "one value",
    "a list",
    "a list of lists",
];

/// Refuses a title of more than one value and a facet deeper than its panel's layers; notes facets.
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
    for (place, cell, split) in &shapes.facets {
        let deepest = shapes
            .layers
            .iter()
            .filter(|layer| layer.cell == *cell)
            .map(|layer| layer.depth)
            .max()
            .unwrap_or_default();
        for (name, facet) in ["facet", "facet_rows"]
            .into_iter()
            .zip(split)
        {
            let Some(facet) = facet else {
                continue;
            };
            if facet.depth > deepest {
                return Err(Refusal::at(
                    &format!("{place}/{name}"),
                    "this is deeper than the positions of every layer, so no mark is in one panel",
                ));
            }
            note(&mut shapes.keys, facet, false);
        }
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
    let positions: Vec<(&'static str, &Shape)> = super::positions(mark)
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
    let cells = mark.mark == Mark::Cells;
    if cells && depth != 1 {
        return Err(Refusal::at(
            &place(deepest),
            format!("cells are a list of points, a grid to a figure, and this gives {words}"),
        ));
    }
    if mark.mark == Mark::Line && depth == 0 {
        return Err(Refusal::at(
            &place(deepest),
            "a line runs through a list of points, and this is one value per figure",
        ));
    }
    let names = |name: &str| (name == "x" && mark.mark.names()) || (cells && name == "y");
    if let Some((name, shape)) = positions
        .iter()
        .find(|(name, shape)| !shape.numbers && !(shape.names && names(name)))
    {
        let why = match *name {
            _ if !shape.names && names(name) => {
                "a date or a time is no position yet: cast it to a number, or write it as text"
            }
            "x" => "a position is a number: names on `x` are for dots, bars, cells and `rule_x`",
            _ => "a position is a number",
        };
        return Err(Refusal::at(&place(name), why));
    }
    if let Some(hue) = named.get("hue") {
        let ramped = matches!(
            mark.mark,
            Mark::Dots | Mark::Line | Mark::Cells | Mark::Segment
        );
        if hue.numbers != cells && !(hue.numbers && ramped) {
            let why = match cells {
                true => "the hue of cells is a number, along the ramp",
                false => "a hue of numbers is for dots, lines, segments and cells",
            };
            return Err(Refusal::at(&place("hue"), why));
        }
        note(keys, hue, hue.numbers);
    }
    for name in ["shape", "x", "x_group", "y"] {
        if let Some(shape) = named
            .get(name)
            .filter(|shape| name == "shape" || name == "x_group" || !shape.numbers)
        {
            note(keys, shape, false);
        }
    }
    let named_x = named
        .get("x")
        .is_some_and(|x| !x.numbers);
    let ramped = named
        .get("hue")
        .is_some_and(|hue| hue.numbers);
    if mark.dodge == Some(true) && ((!named_x && mark.mark != Mark::Bar) || ramped) {
        let why = "`dodge` sets the values of a `hue` of text beside each other at each name on \
                   `x`, or at each number for bars";
        return Err(Refusal::at(&place("dodge"), why));
    }
    if named.contains_key("x_group") && !named_x {
        let why = "group labels name runs of names on `x`, and this `x` is numbers";
        return Err(Refusal::at(&place("x_group"), why));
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
