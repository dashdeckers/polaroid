//! The picture of one row, by the code `plan` runs for each row, as a PNG or an SVG.

use std::panic::{AssertUnwindSafe, catch_unwind};

use polars::prelude::{DataFrame, Schema};
use zink_figure::cache::Cache;
use zink_figure::{Figure, Held, Target};
use zink_list::kurbo::Size;
use zink_list::lower;

use super::hover::hover;
use super::{Row, figure, prepared, view};
use crate::Error;
use crate::columns::Columns;
use crate::spec::{Format, Plot};

/// Device pixels to each pixel of the figure, as a dense screen shows it.
const SCALE: f64 = 2.0;

/// Returns the picture of `row` of `rows` over `schema` as `plan` draws it, a panic refused.
pub fn picture(
    plot: &Plot,
    schema: &Schema,
    rows: &DataFrame,
    row: usize,
) -> Result<Vec<u8>, Error> {
    if row >= rows.height() {
        return Err(Error::of(format!(
            "there is no row {row} of {}",
            rows.height()
        )));
    }
    guarded(|| {
        let (columns, kept) = prepared(plot, schema, rows)?;
        let read = Row::read(&columns, |name| rows.column(name), row, kept)?;
        pictured(plot, &columns, &read)
    })
    .map(|(picture, _)| picture)
}

/// Returns the picture of the figure of `row` in the plot's view, and what it says if asked.
pub(crate) fn pictured(
    plot: &Plot,
    columns: &Columns,
    row: &Row,
) -> Result<(Vec<u8>, Option<String>), Error> {
    let drawn = figure(plot, columns, row)?;
    let size = Size::new(plot.width, plot.height);
    let mut cache = Cache::default();
    let held = view::held(&plot.view, &drawn, size, &mut cache);
    let said = plot
        .hover
        .then(|| hover(&drawn.0, size, &held, &mut cache));
    Ok((encoded(plot, &drawn.0, &held)?, said))
}

/// Returns what `work` returns, or an error with the text of its panic.
pub(crate) fn guarded<T>(work: impl FnOnce() -> Result<T, Error>) -> Result<T, Error> {
    catch_unwind(AssertUnwindSafe(work))
        .map_err(|panic| {
            let why = panic
                .downcast_ref::<&str>()
                .map(|text| text.to_string())
                .or_else(|| {
                    panic
                        .downcast_ref::<String>()
                        .cloned()
                })
                .unwrap_or_else(|| "a panic with no message".to_owned());
            Error::of(format!("a panic while drawing: {why}"))
        })
        .and_then(|picture| picture)
}

/// Returns the bytes of `figure` at the plot's size with `held`'s scales, in the plot's format:
/// a PNG or the text of an SVG.
fn encoded(
    plot: &Plot,
    figure: &Figure,
    held: &Held,
) -> Result<Vec<u8>, Error> {
    let size = Size::new(plot.width, plot.height);
    let refused = |wrong: &dyn std::fmt::Display| Error::of(wrong.to_string());
    match plot.format {
        Format::Svg => {
            let list = figure.draw_with(&mut Cache::default(), size, Target::Vector, held);
            let lowered =
                lower::lower(&list, zink_svg::CAPS, zink_raster::SWEEP).map_err(|e| refused(&e))?;
            let text = zink_svg::write(&lowered.list, &zink_svg::Options::default())
                .map_err(|e| refused(&e))?;
            Ok(text.into_bytes())
        }
        Format::Png => {
            let target = Target::File { scale: SCALE };
            let list = figure.draw_with(&mut Cache::default(), size, target, held);
            let pixels = zink_raster::render(&list, SCALE).map_err(|e| refused(&e))?;
            zink_raster::png::encode(&pixels).map_err(|e| refused(&e))
        }
    }
}
