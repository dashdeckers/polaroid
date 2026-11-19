//! The look a layer has of its own: its fixed colour, and the colour and line width of a rule.

use rustd3_core::color::Rgb;
use rustd3_core::scale::AnyContinuous;
use rustd3_figure::mark::Rule;

use super::colours::palette;
use crate::spec::{Layer, Plot};
use crate::valid::colour_of;

/// Returns the layer's own colour: its `colour`, or the palette's first if only translucent.
pub(super) fn fixed(
    plot: &Plot,
    layer: &Layer,
) -> Option<Rgb> {
    let opacity = match layer {
        Layer::Dots(_) => None,
        _ => layer.opacity(),
    };
    let colour = layer
        .colour()
        .and_then(|colour| colour_of(colour).ok())
        .or_else(|| {
            opacity.and_then(|_| {
                palette(plot.palette)
                    .first()
                    .copied()
            })
        })?;
    Some(colour.with_opacity(opacity.unwrap_or(colour.opacity)))
}

/// Returns `rule` in the layer's colour and line width, where it has them.
pub(super) fn ruled(
    rule: Rule<AnyContinuous>,
    colour: Option<Rgb>,
    linewidth: Option<f64>,
) -> Rule<AnyContinuous> {
    let rule = match colour {
        Some(colour) => rule.color(colour),
        None => rule,
    };
    match linewidth {
        Some(linewidth) => rule.width(linewidth),
        None => rule,
    }
}
