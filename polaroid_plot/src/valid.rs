//! The rules of a plot's args, judged on the args alone.

mod layer;
mod shares;

use std::collections::BTreeMap;

use polaroid_core::{Pointer, Refusal};
use rustd3_core::format;

pub(crate) use self::layer::colour_of;
use self::layer::valid_layer;
use self::shares::valid_shares;
use crate::spec::{Axis, Mark, Plot, Scale, key};

/// Refuses a field outside its mark's row, a size, colour, axis, opacity or grid it cannot draw.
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
    valid_wraps(plot)?;
    valid_shares(plot)?;
    let mut firsts = BTreeMap::new();
    for (at, cell, panel) in plot.grid() {
        if panel
            .layers
            .is_empty()
        {
            let why = "a panel has a layer or more";
            return Err(Refusal::at(&format!("{at}/layers"), why));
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
            return Err(Refusal::at(&format!("{at}/y_axis/scale"), why));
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
            let (first, kept) = firsts
                .entry((name, key(share, false, cell)))
                .or_insert_with(|| (place.clone(), made.clone()));
            if *kept != made {
                let why = format!(
                    "panels sharing a scale agree on `scale`, `limits` and `fit`, as at {first}"
                );
                return Err(Refusal::at(&place, why));
            }
        }
    }
    for (value, colour) in &plot.colours {
        let at = Pointer::from("/colours").join(value);
        colour_of(colour).map_err(|why| Refusal {
            at: Some(at),
            ..Refusal::of(why)
        })?;
    }
    for (at, colour) in std::iter::once((String::new(), &plot.colour_axis)).chain(
        plot.grid()
            .iter()
            .filter_map(|(at, _, panel)| {
                Some((
                    at.clone(),
                    panel
                        .colour_axis
                        .as_ref()?,
                ))
            })
            .collect::<Vec<_>>(),
    ) {
        valid_axis(
            colour.limits,
            colour.scale,
            &colour.format,
            &format!("{at}/colour_axis"),
        )?;
    }
    Ok(())
}

/// Refuses ratios that do not fit `panels`, and beside `panels` a short row or a one-panel field.
fn valid_grid(plot: &Plot) -> Result<(), Refusal> {
    let (rows, widest) = (plot.panels.len(), plot.widest());
    for (at, ratios, count, track) in [
        ("/height_ratios", &plot.height_ratios, rows, "row"),
        ("/width_ratios", &plot.width_ratios, widest, "column"),
    ] {
        let Some(ratios) = ratios else {
            continue;
        };
        if rows == 0 {
            return Err(Refusal::at(at, "ratios go with `panels`"));
        }
        if ratios.len() != count {
            let given = ratios.len();
            let why =
                format!("one ratio a {track} of `panels`, which has {count}; this has {given}");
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
    let facet = "a facet goes into the panel it splits, beside its `layers`";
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
            "/col_wrap",
            plot.col_wrap
                .is_some(),
            facet,
        ),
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
    if !plot
        .panels
        .iter()
        .flatten()
        .any(Option::is_some)
    {
        let why = "a plot has a panel or more: `null` leaves a cell empty";
        return Err(Refusal::at("/panels", why));
    }
    Ok(())
}

/// Refuses a title on a faceted panel, and a `col_wrap` without `facet`, beside `facet_rows`, or 0.
fn valid_wraps(plot: &Plot) -> Result<(), Refusal> {
    for (at, _, panel) in plot.grid() {
        if panel
            .title
            .is_some()
            && (panel
                .facet
                .is_some()
                || panel
                    .facet_rows
                    .is_some())
        {
            let why = "a faceted panel is titled by its facets: leave out `title`";
            return Err(Refusal::at(&format!("{at}/title"), why));
        }
        let Some(wrap) = panel.col_wrap else {
            continue;
        };
        let why = match (&panel.facet, &panel.facet_rows, wrap) {
            (None, ..) => "`col_wrap` wraps the facets of a `facet`, and there is none",
            (_, Some(_), _) => "a wrapped `facet` makes its own rows: leave out `facet_rows`",
            (.., 0) => "`col_wrap` is a count of facets in a row, 1 or more",
            _ => continue,
        };
        return Err(Refusal::at(&format!("{at}/col_wrap"), why));
    }
    Ok(())
}

/// Refuses limits at `at` that do not rise, or that start a log axis at 0 or less.
pub(crate) fn valid_limits(
    [least, most]: [f64; 2],
    scale: Scale,
    at: &str,
) -> Result<(), Refusal> {
    if !(least.is_finite() && most.is_finite() && least < most) {
        return Err(Refusal::at(
            at,
            format!("limits rise from the first to the second, not {least} to {most}"),
        ));
    }
    if scale == Scale::Log && least <= 0.0 {
        return Err(Refusal::at(at, "a log axis starts above 0"));
    }
    Ok(())
}

/// Refuses limits that do not rise, log limits from 0 or less, and a format d3 cannot read.
fn valid_axis(
    limits: Option<[f64; 2]>,
    scale: Scale,
    written: &Option<String>,
    at: &str,
) -> Result<(), Refusal> {
    if let Some(limits) = limits {
        valid_limits(limits, scale, &format!("{at}/limits"))?;
    }
    if let Some(Err(wrong)) = written
        .as_deref()
        .map(format::format)
    {
        return Err(Refusal::at(&format!("{at}/format"), wrong.to_string()));
    }
    Ok(())
}
