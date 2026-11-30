//! The rule of depth and the kinds of values each channel takes, judged on the columns alone.

use polaroid_core::Refusal;

use super::{Channels, Fields, Key, Shape, Shapes};
use crate::spec::{Field, Layer, Mark};

/// The words for a value of each depth, as a refusal writes them.
const DEPTHS: [&str; 3] = [
    "one value",
    "a list",
    "a list of lists",
];

/// Refuses a facet deeper than its panel's layers, and notes the facets.
pub(super) fn follows(mut shapes: Shapes) -> Result<Shapes, Refusal> {
    for panel in &shapes.grid {
        let deepest = shapes
            .layers
            .iter()
            .filter(|layer| layer.cell == panel.cell)
            .map(|layer| layer.depth)
            .max()
            .unwrap_or_default();
        for (name, facet) in ["facet", "facet_rows"]
            .into_iter()
            .zip(&panel.facets)
        {
            let Some(facet) = facet else {
                continue;
            };
            if facet.depth > deepest {
                return Err(Refusal::at(
                    &format!("{}/{name}", panel.at),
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
    named: Fields,
    tips: Vec<Shape>,
    keys: &mut Vec<Key>,
) -> Result<Channels, Refusal> {
    let place = |field: Field| format!("{at}/{field}");
    let positions: Vec<(Field, &Shape)> = mark
        .channels()
        .into_iter()
        .filter(|(field, _)| field.position())
        .filter_map(|(field, _)| Some((field, named.get(&field)?)))
        .collect();
    let Some((deepest, depth)) = positions
        .iter()
        .rev()
        .max_by_key(|(_, shape)| shape.depth)
        .map(|(field, shape)| (*field, shape.depth))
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
    let names =
        |field: Field| (field == Field::X && mark.mark.names()) || (cells && field == Field::Y);
    if let Some((field, shape)) = positions
        .iter()
        .find(|(field, shape)| !shape.numbers && !(shape.names && names(*field)))
    {
        let why = match *field {
            _ if !shape.names => {
                "a date or a time is no position yet: cast it to a number, or write it as text"
            }
            Field::X => {
                "a position is a number: names on `x` are for dots, bars, cells and `rule_x`"
            }
            _ => "a position is a number",
        };
        return Err(Refusal::at(&place(*field), why));
    }
    if let Some(hue) = named.get(&Field::Hue) {
        let ramped = matches!(
            mark.mark,
            Mark::Dots | Mark::Line | Mark::Cells | Mark::Segment
        );
        if hue.numbers != cells && !(hue.numbers && ramped) {
            let why = match cells {
                true => "the hue of cells is a number, along the ramp",
                false => "a hue of numbers is for dots, lines, segments and cells",
            };
            return Err(Refusal::at(&place(Field::Hue), why));
        }
        note(keys, hue, hue.numbers);
    }
    for field in [
        Field::Shape,
        Field::X,
        Field::XGroup,
        Field::Y,
    ] {
        if let Some(shape) = named
            .get(&field)
            .filter(|shape| matches!(field, Field::Shape | Field::XGroup) || !shape.numbers)
        {
            note(keys, shape, false);
        }
    }
    let named_x = named
        .get(&Field::X)
        .is_some_and(|x| !x.numbers);
    let ramped = named
        .get(&Field::Hue)
        .is_some_and(|hue| hue.numbers);
    if mark.dodge == Some(true) && ((!named_x && mark.mark != Mark::Bar) || ramped) {
        let why = "`dodge` sets the values of a `hue` of text beside each other at each name on \
                   `x`, or at each number for bars";
        return Err(Refusal::at(&place(Field::Dodge), why));
    }
    if named.contains_key(&Field::XGroup) && !named_x {
        let why = "group labels name runs of names on `x`, and this `x` is numbers";
        return Err(Refusal::at(&place(Field::XGroup), why));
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
