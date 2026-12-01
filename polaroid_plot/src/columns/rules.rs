//! The rule of depth and the kinds of values each channel takes, judged on the columns alone.

use polaroid_core::Refusal;

use super::{Channel, Channels, Columns, Fields, Kept};
use crate::spec::{Field, GridAt, Layer, Mark};

/// The words for a value of each depth, as a refusal writes them.
const DEPTHS: [&str; 3] = [
    "one value",
    "a list",
    "a list of lists",
];

/// Refuses a facet deeper than its panel's layers, and notes the facets.
pub(super) fn follows(mut columns: Columns) -> Result<Columns, Refusal> {
    for panel in &columns.grid {
        let deepest = columns
            .layers
            .iter()
            .filter(|layer| layer.grid_at == panel.grid_at)
            .map(|layer| layer.depth)
            .max()
            .unwrap_or_default();
        for (name, facet) in ["facet", "facet_rows"]
            .into_iter()
            .zip(&panel.keys)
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
            note(&mut columns.kept, facet, false);
        }
    }
    Ok(columns)
}

/// Returns the channels of `layer`, refusing what its mark cannot draw; notes what is kept.
pub(super) fn layered(
    layer: &Layer,
    (at, grid_at): (String, GridAt),
    fields: Fields,
    tips: Vec<Channel>,
    kept: &mut Vec<Kept>,
) -> Result<Channels, Refusal> {
    let place = |field: Field| format!("{at}/{field}");
    let positions: Vec<(Field, &Channel)> = layer
        .channels()
        .into_iter()
        .filter(|(field, _)| field.position())
        .filter_map(|(field, _)| Some((field, fields.get(&field)?)))
        .collect();
    let Some((deepest, depth)) = positions
        .iter()
        .rev()
        .max_by_key(|(_, channel)| channel.depth)
        .map(|(field, channel)| (*field, channel.depth))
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
    let cells = layer.mark == Mark::Cells;
    if cells && depth != 1 {
        return Err(Refusal::at(
            &place(deepest),
            format!("cells are a list of points, a grid to a figure, and this gives {words}"),
        ));
    }
    if layer.mark == Mark::Line && depth == 0 {
        return Err(Refusal::at(
            &place(deepest),
            "a line runs through a list of points, and this is one value per figure",
        ));
    }
    let names = |field: Field| {
        (field == Field::X
            && layer
                .mark
                .takes_names())
            || (cells && field == Field::Y)
    };
    if let Some((field, channel)) = positions
        .iter()
        .find(|(field, channel)| !channel.of_numbers && !(channel.of_names && names(*field)))
    {
        let why = match *field {
            _ if !channel.of_names => {
                "a date or a time is no position yet: cast it to a number, or write it as text"
            }
            Field::X => {
                "a position is a number: names on `x` are for dots, bars, cells and `rule_x`"
            }
            _ => "a position is a number",
        };
        return Err(Refusal::at(&place(*field), why));
    }
    if let Some(hue) = fields.get(&Field::Hue) {
        let takes_ramp = matches!(
            layer.mark,
            Mark::Dots | Mark::Line | Mark::Cells | Mark::Segment
        );
        if hue.of_numbers != cells && !(hue.of_numbers && takes_ramp) {
            let why = match cells {
                true => "the hue of cells is a number, along the ramp",
                false => "a hue of numbers is for dots, lines, segments and cells",
            };
            return Err(Refusal::at(&place(Field::Hue), why));
        }
        note(kept, hue, hue.of_numbers);
    }
    for field in [
        Field::Shape,
        Field::X,
        Field::XGroup,
        Field::Y,
    ] {
        if let Some(channel) = fields
            .get(&field)
            .filter(|channel| matches!(field, Field::Shape | Field::XGroup) || !channel.of_numbers)
        {
            note(kept, channel, false);
        }
    }
    let x_names = fields
        .get(&Field::X)
        .is_some_and(|x| !x.of_numbers);
    let hue_numbers = fields
        .get(&Field::Hue)
        .is_some_and(|hue| hue.of_numbers);
    if layer.dodge == Some(true) && ((!x_names && layer.mark != Mark::Bar) || hue_numbers) {
        let why = "`dodge` sets the values of a `hue` of text beside each other at each name on \
                   `x`, or at each number for bars";
        return Err(Refusal::at(&place(Field::Dodge), why));
    }
    if fields.contains_key(&Field::XGroup) && !x_names {
        let why = "group labels name runs of names on `x`, and this `x` is numbers";
        return Err(Refusal::at(&place(Field::XGroup), why));
    }
    let channels = Channels {
        at,
        grid_at,
        fields,
        tips,
        depth,
        deepest,
    };
    if let Some((place, channel)) = channels
        .places()
        .find(|(_, channel)| channel.depth > depth)
    {
        let deeper = DEPTHS
            .get(channel.depth)
            .unwrap_or(&"lists of lists");
        return Err(Refusal::at(
            &place,
            format!("this gives {deeper}, deeper than the positions, which give {words}"),
        ));
    }
    Ok(channels)
}

/// Notes once that `channel` is kept over the frame: its values, or its two `ends`.
fn note(
    kept: &mut Vec<Kept>,
    channel: &Channel,
    ends: bool,
) {
    let noted = Kept {
        name: channel.name.clone(),
        depth: channel.depth,
        ends,
    };
    if !kept.contains(&noted) {
        kept.push(noted);
    }
}
