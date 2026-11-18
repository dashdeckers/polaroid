//! The pictures of the handbook: the first figure of each example as an SVG with its text as text.

use std::fs;
use std::path::PathBuf;

use rustd3_figure::kurbo::Size;
use rustd3_figure::{lower, svg};
use serde_json::Value;

use super::examples::{peak, scatter, trips};
use super::{Result, figures};

/// Returns the SVG of the first figure of `example`, with `<text>` so that the file reads.
fn picture((rows, args): (Value, Value)) -> Result<String> {
    let size = Size::new(
        args["width"]
            .as_f64()
            .ok_or("no width")?,
        args["height"]
            .as_f64()
            .ok_or("no height")?,
    );
    let figure = figures(rows, args)?
        .into_iter()
        .next()
        .ok_or("no figure")?;
    let lowered = lower::lower(&figure.draw(size), svg::CAPS)?;
    let options = svg::Options::default().text(svg::Text::Elements);
    Ok(svg::write(&lowered.list, &options)?)
}

/// Checks `drawn` against the picture `name` in `docs/plot/pictures`, written there if missing.
fn same(
    name: &str,
    drawn: &str,
) -> Result {
    let kept = PathBuf::from(format!("../docs/plot/pictures/{name}.svg"));
    match fs::read_to_string(&kept) {
        Ok(text) => assert!(text == drawn, "the picture {name} changed"),
        Err(_) => fs::write(&kept, drawn)?,
    }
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
