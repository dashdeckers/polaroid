//! The pictures of the handbook: the first figure of each example as an SVG with its text as text.

use std::path::PathBuf;
use std::{env, fs};

use serde_json::Value;
use zink_figure::Figure;
use zink_list::kurbo::Size;
use zink_list::lower;

use super::examples::{
    axles,
    bearings,
    ceilings,
    heat,
    hills,
    margins,
    own_ramps,
    peak,
    scatter,
    sparkline,
    speeds,
    trips,
    wrapped,
};
use super::{Result, figures};

/// Returns the SVG of the first figure of `example`, clean by Zink's check, with `<text>`.
pub(crate) fn picture((rows, args): (Value, Value)) -> Result<String> {
    let size = size(&args)?;
    let figure = figures(rows, args)?
        .into_iter()
        .next()
        .ok_or("no figure")?;
    assert_eq!(figure.check(size), []);
    svg_of(&figure, size)
}

/// Returns the size of the figures of `args`.
pub(crate) fn size(args: &Value) -> Result<Size> {
    Ok(Size::new(
        args["width"]
            .as_f64()
            .ok_or("no width")?,
        args["height"]
            .as_f64()
            .ok_or("no height")?,
    ))
}

/// Returns the SVG of `figure` at `size`, with `<text>` so that the file reads.
pub(crate) fn svg_of(
    figure: &Figure<'static>,
    size: Size,
) -> Result<String> {
    let lowered = lower::lower(&figure.draw(size), zink_svg::CAPS, zink_raster::SWEEP)?;
    let options = zink_svg::Options::default().text(zink_svg::Text::Elements);
    Ok(zink_svg::write(&lowered.list, &options)?)
}

/// Checks `drawn` against the picture `name`; with `POLAROID_PICTURES=write` it writes it instead.
pub(crate) fn same(
    name: &str,
    drawn: &str,
) -> Result {
    let kept = PathBuf::from(format!("../docs_polaroid/plot/pictures/{name}.svg"));
    if env::var("POLAROID_PICTURES").is_ok_and(|asked| asked == "write") {
        return Ok(fs::write(&kept, drawn)?);
    }
    let text = fs::read_to_string(&kept).map_err(|_| {
        format!("the picture {name} is missing: write it with POLAROID_PICTURES=write")
    })?;
    assert!(text == drawn, "the picture {name} changed");
    Ok(())
}

#[test]
fn the_peak_is_drawn_as_its_picture() -> Result {
    same("peak", &picture(peak())?)
}

#[test]
fn the_trip_is_drawn_as_its_picture() -> Result {
    same("trips", &picture(trips())?)
}

#[test]
fn the_scatter_is_drawn_as_its_picture() -> Result {
    same("scatter", &picture(scatter())?)
}

#[test]
fn the_speeds_in_a_panel_a_case_are_drawn_as_their_picture() -> Result {
    same("speeds", &picture(speeds())?)
}

#[test]
fn the_low_orders_as_cells_are_drawn_as_their_picture() -> Result {
    same("heat", &picture(heat())?)
}

#[test]
fn the_spectrum_over_its_speed_is_drawn_as_its_picture() -> Result {
    same("sparkline", &picture(sparkline())?)
}

#[test]
fn the_bearings_on_one_y_and_on_their_own_are_drawn_as_their_pictures() -> Result {
    same("bearings-shared", &picture(bearings(true))?)?;
    same("bearings-own", &picture(bearings(false))?)
}

#[test]
fn the_low_orders_as_cells_with_their_margins_are_drawn_as_their_picture() -> Result {
    same("margins", &picture(margins())?)
}

#[test]
fn the_spectra_by_axle_over_one_sparkline_are_drawn_as_their_picture() -> Result {
    same("axles", &picture(axles())?)
}

#[test]
fn a_spectrum_without_its_hill_lists_no_hill_in_its_legend_as_its_picture() -> Result {
    same("hills", &picture(hills())?)
}

#[test]
fn a_spectrum_up_to_the_ceiling_its_row_gives_is_drawn_as_its_picture() -> Result {
    same("ceilings", &picture(ceilings())?)
}

#[test]
fn seven_cases_wrapped_four_to_a_row_are_drawn_as_their_picture() -> Result {
    same("wrapped", &picture(wrapped())?)
}

#[test]
fn two_titled_panels_the_right_on_its_own_ramp_are_drawn_as_their_picture() -> Result {
    same("own-ramps", &picture(own_ramps())?)
}
