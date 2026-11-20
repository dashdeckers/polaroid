//! The rules of a plot's args, judged on the args alone.

use polaroid_core::{Pointer, Refusal};
use polars::prelude::Expr;
use rustd3_core::color::Rgb;
use rustd3_core::format;

use crate::spec::{Axis, Layer, Plot, Scale};

/// Refuses a size, colour, axis, opacity or grid that cannot be drawn, at its field.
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
    valid_grid(plot)?;
    for panel in plot.grid() {
        let at = &panel.at;
        if panel
            .layers
            .is_empty()
        {
            let who = if at.is_empty() { "plot" } else { "panel" };
            return Err(Refusal::at(
                &format!("{at}/layers"),
                format!("a {who} has a layer or more"),
            ));
        }
        for (i, layer) in panel
            .layers
            .iter()
            .enumerate()
        {
            valid_layer(layer, &format!("{at}/layers/{i}"))?;
        }
        for (axis, name) in [
            (panel.x_axis, "x_axis"),
            (panel.y_axis, "y_axis"),
        ] {
            valid_axis(
                axis.limits,
                axis.scale,
                &axis.format,
                &format!("{at}/{name}"),
            )?;
        }
    }
    for (value, colour) in &plot.colours {
        let at = Pointer::from("/colours").join(value);
        colour_of(colour).map_err(|why| Refusal {
            at: Some(at),
            ..Refusal::of(why)
        })?;
    }
    let colour = &plot.colour_axis;
    valid_axis(colour.limits, colour.scale, &colour.format, "/colour_axis")
}

/// Refuses ratios that do not fit `panels`, and beside `panels` a short row or a one-panel field.
fn valid_grid(plot: &Plot) -> Result<(), Refusal> {
    let (rows, widest) = (plot.panels.len(), plot.widest());
    for (at, ratios, count, tracks) in [
        ("/height_ratios", &plot.height_ratios, rows, "rows"),
        ("/width_ratios", &plot.width_ratios, widest, "columns"),
    ] {
        let Some(ratios) = ratios else {
            continue;
        };
        if rows == 0 {
            return Err(Refusal::at(at, "ratios go with `panels`"));
        }
        if ratios.len() != count {
            let why = format!(
                "the panels have {count} {tracks}, and this {} ratios",
                ratios.len()
            );
            return Err(Refusal::at(at, why));
        }
        if let Some((i, ratio)) = ratios
            .iter()
            .enumerate()
            .find(|(_, ratio)| !(ratio.is_finite() && **ratio > 0.0))
        {
            let why = format!("a ratio is more than 0, not {ratio}");
            return Err(Refusal::at(&format!("{at}/{i}"), why));
        }
    }
    if rows == 0 {
        return Ok(());
    }
    let own = "each of the `panels` has its own `layers`, `x_axis` and `y_axis`";
    let facet = "a facet goes with no `panels` yet: `figures` by a key draws a figure a value";
    let beside = [
        (
            "/layers",
            !plot
                .layers
                .is_empty(),
            own,
        ),
        ("/x_axis", plot.x_axis != Axis::default(), own),
        ("/y_axis", plot.y_axis != Axis::default(), own),
        ("/facet", plot.facet.is_some(), facet),
        (
            "/facet_rows",
            plot.facet_rows
                .is_some(),
            facet,
        ),
    ];
    if let Some((at, _, why)) = beside
        .into_iter()
        .find(|(_, given, _)| *given)
    {
        return Err(Refusal::at(at, why));
    }
    if let Some(r) = plot
        .panels
        .iter()
        .position(|row| row.len() < widest)
    {
        let why =
            format!("a row has a cell for each of the {widest} columns: `null` leaves one empty");
        return Err(Refusal::at(&format!("/panels/{r}"), why));
    }
    Ok(())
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
