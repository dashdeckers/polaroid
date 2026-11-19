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

/// Refuses a hue that is no colour, an opacity out of 0 to 1, and a rect with one of `y`, `y2`.
fn valid_layer(
    layer: &Layer,
    at: &str,
) -> Result<(), Refusal> {
    if let Some(hue) = layer.hue() {
        colour_of(hue).map_err(|why| Refusal::at(&format!("{at}/hue"), why))?;
    }
    if let Some(opacity) = layer.opacity()
        && !(0.0..=1.0).contains(&opacity)
    {
        return Err(Refusal::at(
            &format!("{at}/opacity"),
            format!("an opacity is from 0 to 1, and {opacity} is not"),
        ));
    }
    if layer
        .opacity()
        .is_some()
        && layer
            .colour()
            .is_some()
        && !matches!(layer, Layer::Dots(_))
    {
        return Err(Refusal::at(
            &format!("{at}/opacity"),
            "an opacity beside a `colour` waits for rustd3's next revision",
        ));
    }
    if let Layer::Rect(rect) = layer {
        match (&rect.y, &rect.y2) {
            (Some(_), None) => return Err(Refusal::at(&format!("{at}/y"), "a `y` needs a `y2`")),
            (None, Some(_)) => return Err(Refusal::at(&format!("{at}/y2"), "a `y2` needs a `y`")),
            (None, None) => {
                return Err(Refusal::at(
                    &format!("{at}/y"),
                    "a rect over the whole height waits for rustd3's next revision",
                ));
            }
            (Some(_), Some(_)) => {}
        }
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
