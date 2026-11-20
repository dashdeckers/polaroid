//! The rules of a plot's args, judged on the args alone.

use polaroid_core::{Pointer, Refusal};
use rustd3_core::color::Rgb;
use rustd3_core::format;

use crate::spec::{Axis, Fit, Layer, Plot, Scale};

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
    if plot.colour_axis.fit != Fit::All {
        return Err(Refusal::at(
            "/colour_axis/fit",
            "the colours fit every value of the frame: set `limits` to narrow them",
        ));
    }
    valid_axis(&plot.x_axis, "/x_axis")?;
    valid_axis(&plot.y_axis, "/y_axis")?;
    valid_axis(&plot.colour_axis, "/colour_axis")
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
    let pairs = match layer {
        Layer::Rect(rect) => vec![
            [
                ("x", rect.x.is_some()),
                ("x2", rect.x2.is_some()),
            ],
            [
                ("y", rect.y.is_some()),
                ("y2", rect.y2.is_some()),
            ],
        ],
        Layer::RuleX(rule) => vec![[
            ("y", rule.y.is_some()),
            ("y2", rule.y2.is_some()),
        ]],
        Layer::RuleY(rule) => vec![[
            ("x", rule.x.is_some()),
            ("x2", rule.x2.is_some()),
        ]],
        _ => Vec::new(),
    };
    if let Some([(one, first), (other, _)]) = pairs
        .iter()
        .find(|[(_, one), (_, other)]| one != other)
    {
        let (given, missing) = if *first { (one, other) } else { (other, one) };
        return Err(Refusal::at(
            &format!("{at}/{given}"),
            format!("`{given}` comes with `{missing}`, or neither is given"),
        ));
    }
    let Layer::Rect(rect) = layer else {
        return Ok(());
    };
    if rect.x.is_none() && rect.y.is_none() {
        return Err(Refusal::at(
            at,
            "a rect has `x` and `x2`, `y` and `y2`, or both",
        ));
    }
    if (rect.x.is_none() || rect.y.is_none()) && !rect.tip.is_empty() {
        return Err(Refusal::at(
            &format!("{at}/tip"),
            "a rect over the whole width or height shows no tip",
        ));
    }
    Ok(())
}

/// Refuses limits that do not rise, log limits from 0 or less, and a format d3 cannot read.
fn valid_axis(
    axis: &Axis,
    at: &str,
) -> Result<(), Refusal> {
    if let Some([least, most]) = axis.limits {
        let at = format!("{at}/limits");
        if !(least.is_finite() && most.is_finite() && least < most) {
            return Err(Refusal::at(
                &at,
                format!("limits rise from the first to the second, not {least} to {most}"),
            ));
        }
        if axis.scale == Scale::Log && least <= 0.0 {
            return Err(Refusal::at(&at, "a log axis starts above 0"));
        }
    }
    if let Some(spec) = &axis.format
        && let Err(wrong) = format::format(spec)
    {
        return Err(Refusal::at(&format!("{at}/format"), wrong.to_string()));
    }
    Ok(())
}
