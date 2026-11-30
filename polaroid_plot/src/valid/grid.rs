//! The grid of `panels`: its ratios, the fields beside it, and the wrapping of facets.

use polaroid_core::Refusal;

use crate::spec::{Axis, Placed, Plot};

/// Refuses ratios that do not fit `panels`, and beside `panels` a short row or a one-panel field.
pub(super) fn valid_grid(plot: &Plot) -> Result<(), Refusal> {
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
pub(super) fn valid_wraps(grid: &[Placed]) -> Result<(), Refusal> {
    for (at, _, panel) in grid {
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
