//! The rules of a plot's spec, judged on the spec alone.

mod grid;
mod layer;
mod shares;

use std::collections::BTreeMap;

use zink_d3::format;

use self::grid::{valid_grid, valid_wraps};
pub(crate) use self::layer::colour_of;
use self::layer::valid_layer;
use self::shares::valid_shares;
use crate::Error;
use crate::spec::{Mark, Plot, Scale, shared_by};

/// Refuses a field outside its mark's row, a size, colour, axis, opacity or grid it cannot draw.
pub fn valid(plot: &Plot) -> Result<(), Error> {
    for (at, size) in [
        ("/width", plot.width),
        ("/height", plot.height),
    ] {
        if !(size.is_finite() && size > 0.0) {
            return Err(Error::at(
                at,
                format!("a figure is more than 0 pixels, not {size}"),
            ));
        }
    }
    let grid = plot.grid();
    valid_grid(plot)?;
    valid_wraps(&grid)?;
    valid_shares(plot, &grid)?;
    let mut firsts = BTreeMap::new();
    for (at, grid_at, panel) in &grid {
        if panel
            .layers
            .is_empty()
        {
            let why = "a panel has a layer or more";
            return Err(Error::at(&format!("{at}/layers"), why));
        }
        for (i, layer) in panel
            .layers
            .iter()
            .enumerate()
        {
            valid_layer(layer, &format!("{at}/layers/{i}"))?;
        }
        if panel.y_axis.scale == Scale::Log
            && panel
                .layers
                .iter()
                .any(|layer| layer.mark == Mark::Bar)
        {
            let why = "a bar stands on 0, which a log axis does not hold";
            return Err(Error::at(&format!("{at}/y_axis/scale"), why));
        }
        for (axis, name, share) in [
            (&panel.x_axis, "x_axis", plot.sharex),
            (&panel.y_axis, "y_axis", plot.sharey),
        ] {
            let place = format!("{at}/{name}");
            let numbers = axis
                .limits
                .as_ref()
                .and_then(|[least, most]| {
                    Some([
                        least.number()?,
                        most.number()?,
                    ])
                });
            valid_axis(numbers, axis.scale, &axis.format, &place)?;
            let made = (axis.scale, axis.limits.clone(), axis.fit);
            let (first, made_first) = firsts
                .entry((name, shared_by(share, false, *grid_at)))
                .or_insert_with(|| (place.clone(), made.clone()));
            if *made_first != made {
                let why = format!(
                    "panels sharing a scale agree on `scale`, `limits` and `fit`, as at {first}"
                );
                return Err(Error::at(&place, why));
            }
        }
        if let Some(colour) = &panel.colour_axis {
            let place = format!("{at}/colour_axis");
            valid_axis(colour.limits, colour.scale, &colour.format, &place)?;
        }
    }
    for (value, colour) in &plot.colours {
        let key = value
            .replace('~', "~0")
            .replace('/', "~1");
        colour_of(colour).map_err(|why| Error::at(&format!("/colours/{key}"), why))?;
    }
    for (at, part) in [
        ("/view/x", plot.view.x),
        ("/view/y", plot.view.y),
    ] {
        if let Some([from, to]) = part.filter(|[from, to]| !(from < to && (to - from).is_finite()))
        {
            let why =
                format!("a view rises from its first place to its second, not {from} to {to}");
            return Err(Error::at(at, why));
        }
    }
    let colour = &plot.colour_axis;
    valid_axis(colour.limits, colour.scale, &colour.format, "/colour_axis")
}

/// Refuses limits at `at` that do not rise, or that start a log axis at 0 or less.
pub(crate) fn valid_limits(
    [least, most]: [f64; 2],
    scale: Scale,
    at: &str,
) -> Result<(), Error> {
    if !(least.is_finite() && most.is_finite() && least < most) {
        return Err(Error::at(
            at,
            format!("limits rise from the first to the second, not {least} to {most}"),
        ));
    }
    if scale == Scale::Log && least <= 0.0 {
        return Err(Error::at(at, "a log axis starts above 0"));
    }
    Ok(())
}

/// Refuses limits that do not rise, log limits from 0 or less, and a format d3 cannot read.
fn valid_axis(
    limits: Option<[f64; 2]>,
    scale: Scale,
    format: &Option<String>,
    at: &str,
) -> Result<(), Error> {
    if let Some(limits) = limits {
        valid_limits(limits, scale, &format!("{at}/limits"))?;
    }
    if let Some(Err(wrong)) = format
        .as_deref()
        .map(format::format)
    {
        return Err(Error::at(&format!("{at}/format"), wrong.to_string()));
    }
    Ok(())
}
