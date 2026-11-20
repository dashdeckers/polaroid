//! The rules of one layer's args: its colour, its opacity and the pairs of its ends.

use polaroid_core::Refusal;
use polars::prelude::Expr;
use rustd3_core::color::Rgb;

use crate::spec::Layer;

/// Returns the colour CSS writes as `text`, or why it is none.
pub(crate) fn colour_of(text: &str) -> Result<Rgb, String> {
    text.parse()
        .map_err(|_| format!("`{text}` is no colour"))
}

/// Refuses a `colour` CSS cannot read, an opacity out of 0 to 1, and ends without their pair.
pub(super) fn valid_layer(
    layer: &Layer,
    at: &str,
) -> Result<(), Refusal> {
    if let Some(colour) = layer.colour() {
        colour_of(colour).map_err(|why| Refusal::at(&format!("{at}/colour"), why))?;
    }
    if let Some(opacity) = layer.opacity()
        && !(0.0..=1.0).contains(&opacity)
    {
        return Err(Refusal::at(
            &format!("{at}/opacity"),
            format!("an opacity is from 0 to 1, and {opacity} is not"),
        ));
    }
    valid_ends(layer, at)
}

/// Refuses one end of a span without the other, and a rect of neither pair or a span with tips.
fn valid_ends(
    layer: &Layer,
    at: &str,
) -> Result<(), Refusal> {
    match layer {
        Layer::Rect(rect) => {
            paired(at, ("x", &rect.x), ("x2", &rect.x2))?;
            paired(at, ("y", &rect.y), ("y2", &rect.y2))?;
            if rect.x.is_none() && rect.y.is_none() {
                return Err(Refusal::at(
                    at,
                    "a rect has `x` and `x2`, `y` and `y2`, or both",
                ));
            }
            if (rect.x.is_none() || rect.y.is_none()) && !rect.tip.is_empty() {
                let why = "a rect over the whole width or height shows no tip";
                return Err(Refusal::at(&format!("{at}/tip"), why));
            }
            Ok(())
        }
        Layer::RuleX(rule) => paired(at, ("y", &rule.y), ("y2", &rule.y2)),
        Layer::RuleY(rule) => paired(at, ("x", &rule.x), ("x2", &rule.x2)),
        _ => Ok(()),
    }
}

/// Refuses one of two ends given without the other, at the one given.
fn paired(
    at: &str,
    (one, first): (&str, &Option<Expr>),
    (other, second): (&str, &Option<Expr>),
) -> Result<(), Refusal> {
    let (given, missing) = match (first, second) {
        (Some(_), None) => (one, other),
        (None, Some(_)) => (other, one),
        _ => return Ok(()),
    };
    let why = format!("`{given}` comes with `{missing}`, or neither is given");
    Err(Refusal::at(&format!("{at}/{given}"), why))
}
