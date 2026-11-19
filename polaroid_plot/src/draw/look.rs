//! The look a layer has of its own: its fixed colour, and the colour and width of a rule.

use rustd3_core::color::Rgb;
use rustd3_core::scale::AnyContinuous;
use rustd3_figure::mark::Rule;

use super::colours::palette;
use crate::spec::{Layer, Plot};
use crate::valid::colour_of;

/// Returns the layer's own colour: its hue, or the palette's first if only translucent.
pub(super) fn fixed(
    plot: &Plot,
    layer: &Layer,
) -> Option<Rgb> {
    let opacity = match layer {
        Layer::Dots(_) => None,
        _ => layer.opacity(),
    };
    let hue = layer
        .hue()
        .and_then(|hue| colour_of(hue).ok())
        .or_else(|| {
            opacity.and_then(|_| {
                palette(plot.palette)
                    .first()
                    .copied()
            })
        })?;
    Some(hue.with_opacity(opacity.unwrap_or(hue.opacity)))
}

/// Returns `rule` in the layer's colour and width, where it has them.
pub(super) fn ruled(
    rule: Rule<AnyContinuous>,
    hue: Option<Rgb>,
    width: Option<f64>,
) -> Rule<AnyContinuous> {
    let rule = match hue {
        Some(hue) => rule.color(hue),
        None => rule,
    };
    match width {
        Some(width) => rule.width(width),
        None => rule,
    }
}
