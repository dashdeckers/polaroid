//! The rules of a plot's args, judged on the args alone.

use polaroid_core::{Pointer, Refusal};
use polars::prelude::Expr;
use rustd3_core::color::Rgb;
use rustd3_core::format;

use crate::spec::{Layer, Plot, Scale};

/// Refuses a size, colour, axis or opacity that cannot be drawn, at its field.
pub(crate) fn valid(plot: &Plot) -> Result<(), Refusal> {
    for (at, size) in [
        ("/width", plot.width),
        ("/height", plot.height),
    ] {
        if !(size.is_finite() && size > 0.0) {
            return Err(Refusal::at(
                at,
                format!("a figure is more than 0 pixels, not {size}"),
            ));
        }
    }
    if plot
        .layers
        .is_empty()
    {
        return Err(Refusal::at("/layers", "a plot has a layer or more"));
    }
    for (i, layer) in plot
        .layers
        .iter()
        .enumerate()
    {
        valid_layer(layer, &format!("/layers/{i}"))?;
    }
    for (value, colour) in &plot.colours {
        let at = Pointer::from("/colours").join(value);
        colour_of(colour).map_err(|why| Refusal {
            at: Some(at),
            ..Refusal::of(why)
        })?;
    }
    for (axis, at) in [
        (&plot.x_axis, "/x_axis"),
        (&plot.y_axis, "/y_axis"),
    ] {
        valid_axis(axis.limits, axis.scale, &axis.format, at)?;
    }
    let colour = &plot.colour_axis;
    valid_axis(colour.limits, colour.scale, &colour.format, "/colour_axis")
}

/// Returns the colour CSS writes as `text`, or why it is none.
pub(crate) fn colour_of(text: &str) -> Result<Rgb, String> {
    text.parse()
        .map_err(|_| format!("`{text}` is no colour"))
}

/// Refuses a `colour` CSS cannot read, an opacity out of 0 to 1, and ends without their pair.
fn valid_layer(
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

/// Refuses limits that do not rise, log limits from 0 or less, and a format d3 cannot read.
fn valid_axis(
    limits: Option<[f64; 2]>,
    scale: Scale,
    written: &Option<String>,
    at: &str,
) -> Result<(), Refusal> {
    if let Some([least, most]) = limits {
        let at = format!("{at}/limits");
        if !(least.is_finite() && most.is_finite() && least < most) {
            return Err(Refusal::at(
                &at,
                format!("limits rise from the first to the second, not {least} to {most}"),
            ));
        }
        if scale == Scale::Log && least <= 0.0 {
            return Err(Refusal::at(&at, "a log axis starts above 0"));
        }
    }
    if let Some(Err(wrong)) = written
        .as_deref()
        .map(format::format)
    {
        return Err(Refusal::at(&format!("{at}/format"), wrong.to_string()));
    }
    Ok(())
}
