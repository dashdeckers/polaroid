//! The rules of one layer's args: the fields of its mark, its colour, opacity and pairs of ends.

use polaroid_core::Refusal;
use rustd3_core::color::Rgb;

use crate::spec::{Field, Layer, Mark};

/// Returns the colour CSS writes as `text`, or why it is none.
pub(crate) fn colour_of(text: &str) -> Result<Rgb, String> {
    text.parse()
        .map_err(|_| format!("`{text}` is no colour"))
}

/// Refuses a field the mark does not take or lacks, a colour or opacity it cannot draw, bad ends.
pub(super) fn valid_layer(
    layer: &Layer,
    at: &str,
) -> Result<(), Refusal> {
    let row = layer.mark.row();
    for (field, given) in layer.given() {
        let (name, mark) = (field.name(), row.name);
        if given
            && !row
                .takes
                .contains(&field)
        {
            let why = format!("the mark `{mark}` takes no `{name}`");
            return Err(Refusal::at(&format!("{at}/{name}"), why));
        }
        if !given
            && row
                .requires
                .contains(&field)
        {
            return Err(Refusal::at(at, format!("the mark `{mark}` takes `{name}`")));
        }
    }
    if let Some(colour) = &layer.colour {
        colour_of(colour).map_err(|why| Refusal::at(&format!("{at}/colour"), why))?;
    }
    if let Some(opacity) = layer.opacity
        && !(0.0..=1.0).contains(&opacity)
    {
        return Err(Refusal::at(
            &format!("{at}/opacity"),
            format!("an opacity is from 0 to 1, and {opacity} is not"),
        ));
    }
    valid_ends(layer, row.takes, at)
}

/// Refuses one end of a span without the other, and a rect of neither pair or a span with tips.
fn valid_ends(
    layer: &Layer,
    takes: &[Field],
    at: &str,
) -> Result<(), Refusal> {
    let pairs = [
        (Field::X, &layer.x, Field::X2, &layer.x2),
        (Field::Y, &layer.y, Field::Y2, &layer.y2),
    ];
    for (one, first, other, second) in pairs {
        if takes.contains(&other) && first.is_some() != second.is_some() {
            let (given, missing) = match first {
                Some(_) => (one.name(), other.name()),
                None => (other.name(), one.name()),
            };
            let why = format!("`{given}` comes with `{missing}`, or neither is given");
            return Err(Refusal::at(&format!("{at}/{given}"), why));
        }
    }
    if layer.mark != Mark::Rect {
        return Ok(());
    }
    if layer.x.is_none() && layer.y.is_none() {
        return Err(Refusal::at(
            at,
            "a rect has `x` and `x2`, `y` and `y2`, or both",
        ));
    }
    if (layer.x.is_none() || layer.y.is_none()) && !layer.tip.is_empty() {
        let why = "a rect over the whole width or height shows no tip";
        return Err(Refusal::at(&format!("{at}/tip"), why));
    }
    Ok(())
}
