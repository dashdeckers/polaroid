//! The colours of each `hue`, the same in every figure: of keys or along a ramp, and legends.

use std::collections::BTreeMap;

use polars::prelude::PlSmallStr;
use rustd3_core::color::Rgb;
use rustd3_core::scale::{self, Ordinal};
use rustd3_core::{format, scheme};
use rustd3_figure::colorbar::colorbar;
use rustd3_figure::layout::Cell as Drawn;
use rustd3_figure::legend::{Guide, Inset, Slot, legend};
use rustd3_figure::scale::ScaleRef;
use rustd3_figure::{Figure, theme};

use super::Row;
use super::ramp::{Ramped, ramp};
use super::tracks::Tracks;
use crate::shapes::Shapes;
use crate::spec::{Legend, Palette, Plot};
use crate::valid::colour_of;
use crate::value::Value;

/// The row and the column of the panel whose layers first have a hue.
type Cell = (usize, usize);

/// A colour scale of a figure, from text keys to colours.
pub(crate) type Keys = ScaleRef<Ordinal<String, Rgb>>;

/// The scale of each `hue` by its column, keys with how many it shows or a ramp, and its cell.
pub(crate) struct Colours {
    scales: BTreeMap<PlSmallStr, (Keys, usize, Cell)>,
    ramps: BTreeMap<PlSmallStr, (Ramped, Cell)>,
}

/// Returns the colours of `palette`, in order.
pub(crate) fn palette(palette: Palette) -> &'static [Rgb] {
    match palette {
        Palette::Tab10 => &scheme::CATEGORY10,
        Palette::Colorblind => &scheme::COLORBLIND,
        Palette::Deep => &scheme::DEEP,
        Palette::Muted => &theme::palette::MUTED,
        Palette::Pastel => &theme::palette::PASTEL,
        Palette::Bright => &theme::palette::BRIGHT,
        Palette::Dark => &theme::palette::DARK,
    }
}

impl Colours {
    /// Makes a scale in `figure` of the values each key has in `row`, coloured by their place.
    pub(crate) fn new(
        plot: &Plot,
        shapes: &Shapes,
        row: &Row,
        figure: &mut Figure<'static>,
    ) -> Colours {
        let colours = palette(plot.palette);
        let mut scales = BTreeMap::new();
        let mut ramps = BTreeMap::new();
        for (shape, cell) in shapes
            .layers
            .iter()
            .filter_map(|layer| {
                Some((
                    layer
                        .named
                        .get("hue")?,
                    layer.cell,
                ))
            })
        {
            if scales.contains_key(&shape.name) || ramps.contains_key(&shape.name) {
                continue;
            }
            if shape.numbers {
                let ramp = ramp(plot, row.key(shape, true), figure);
                ramps.insert(shape.name.clone(), (ramp, cell));
                continue;
            }
            let texts = |value: Option<&Value>| -> Vec<String> {
                value
                    .into_iter()
                    .flat_map(Value::leaves)
                    .map(Value::text)
                    .collect()
            };
            let present = texts(
                row.value(shape)
                    .map(AsRef::as_ref),
            );
            let (keys, hues): (Vec<String>, Vec<Rgb>) = texts(row.key(shape, false))
                .into_iter()
                .zip(
                    colours
                        .iter()
                        .cycle(),
                )
                .filter(|(key, _)| present.contains(key))
                .map(|(key, hue)| {
                    let named = plot
                        .colours
                        .get(&key)
                        .and_then(|named| colour_of(named).ok());
                    (key, named.unwrap_or(*hue))
                })
                .unzip();
            let count = keys.len();
            let keys = figure.scale(scale::ordinal(keys, hues));
            scales.insert(shape.name.clone(), (keys, count, cell));
        }
        Colours { scales, ramps }
    }

    /// Returns the scale of the key in the column `name`.
    pub(crate) fn get(
        &self,
        name: &str,
    ) -> Option<Keys> {
        self.scales
            .get(name)
            .map(|(keys, _, _)| *keys)
    }

    /// Returns the ramp of the numbers in the column `name`.
    pub(crate) fn ramp(
        &self,
        name: &str,
    ) -> Option<Ramped> {
        self.ramps
            .get(name)
            .map(|(ramp, _)| *ramp)
    }

    /// Places a legend of each key and a colour bar of each ramp, an inset in its first facet.
    pub(super) fn legends(
        &self,
        plot: &Plot,
        tracks: &Tracks,
        figure: &mut Figure<'static>,
    ) {
        for (name, (keys, count, cell)) in &self.scales {
            let shown = plot.legend != Legend::Auto || *count >= 2;
            placed(
                plot.legend,
                tracks.cell(*cell, (0, 0)),
                shown,
                legend(*keys).title(name.to_string()),
                figure,
            );
        }
        for (name, (ramp, cell)) in &self.ramps {
            let axis = &plot.colour_axis;
            let title = axis
                .label
                .clone()
                .unwrap_or_else(|| name.to_string());
            let mut bar = colorbar(*ramp).title(title);
            if let Some(Ok(written)) = axis
                .format
                .as_deref()
                .map(format::format)
            {
                bar = bar.format(move |number| written.format(number));
            }
            placed(plot.legend, tracks.cell(*cell, (0, 0)), true, bar, figure);
        }
    }
}

/// Places `guide` where `place` says, an inset in the facet at `cell`, if `shown` and not `none`.
fn placed(
    place: Legend,
    cell: Drawn,
    shown: bool,
    guide: impl Guide<'static>,
    figure: &mut Figure<'static>,
) {
    if !shown || place == Legend::None {
        return;
    }
    match corner(place) {
        Some(inset) => {
            figure
                .panel_at(cell)
                .legend(inset, guide);
        }
        None if place == Legend::Below => {
            figure.legend(Slot::Bottom, guide);
        }
        None => {
            figure.legend(Slot::Right, guide);
        }
    }
}

/// Returns the corner of the plot area a legend at `place` sits in, if it sits in one.
fn corner(place: Legend) -> Option<Inset> {
    match place {
        Legend::TopLeft => Some(Inset::TopLeft),
        Legend::TopRight => Some(Inset::TopRight),
        Legend::BottomLeft => Some(Inset::BottomLeft),
        Legend::BottomRight => Some(Inset::BottomRight),
        Legend::Auto | Legend::Right | Legend::Below | Legend::None => None,
    }
}
