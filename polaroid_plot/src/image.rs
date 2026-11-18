//! The image of a figure, as a PNG or as the text of an SVG.

use polaroid_core::Refusal;
use rustd3_figure::cache::Cache;
use rustd3_figure::kurbo::Size;
use rustd3_figure::{Figure, Held, Target, lower, raster, svg};

use crate::spec::{Format, Plot};

/// Device pixels to each pixel of the figure, as a dense screen shows it.
const SCALE: f64 = 2.0;

/// Returns the image of `figure` at the plot's size, in its format.
pub fn image(
    plot: &Plot,
    figure: &Figure,
) -> Result<Vec<u8>, Refusal> {
    let size = Size::new(plot.width, plot.height);
    let refused = |wrong: &dyn std::fmt::Display| Refusal::of(wrong.to_string());
    match plot.format {
        Format::Svg => {
            let lowered = lower::lower(&figure.draw(size), svg::CAPS).map_err(|e| refused(&e))?;
            let text =
                svg::write(&lowered.list, &svg::Options::default()).map_err(|e| refused(&e))?;
            Ok(text.into_bytes())
        }
        Format::Png => {
            let target = Target::File { scale: SCALE };
            let list = figure.draw_with(&mut Cache::default(), size, target, &Held::default());
            let pixels = raster::render(&list, SCALE).map_err(|e| refused(&e))?;
            raster::png::encode(&pixels).map_err(|e| refused(&e))
        }
    }
}
