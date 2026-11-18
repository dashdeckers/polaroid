//! The colours of the values of each `colour` key, the same in every figure, and their legends.

use std::collections::BTreeMap;

use polars::prelude::PlSmallStr;
use rustd3_core::color::Rgb;
use rustd3_core::scale::{self, Ordinal};
use rustd3_core::scheme;
use rustd3_figure::legend::{Inset, Slot, legend};
use rustd3_figure::scale::ScaleRef;
use rustd3_figure::{Figure, theme};

use super::Row;
use crate::spec::{Legend, Palette, Plot};
use crate::value::Value;

/// A colour scale of a figure, from text keys to colours.
pub(crate) type Keys = ScaleRef<Ordinal<String, Rgb>>;

/// The scale of each `colour` key of a figure, by its column, with how many values it shows.
pub(crate) struct Colours {
    scales: BTreeMap<PlSmallStr, (Keys, usize)>,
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
        row: &Row,
        figure: &mut Figure<'static>,
    ) -> Colours {
        let colours = palette(plot.palette);
        let mut scales = BTreeMap::new();
        for i in 0..plot.layers.len() {
            let Some((shape, value)) = row.get(&format!("/layers/{i}/colour")) else {
                continue;
            };
            if scales.contains_key(&shape.name) {
                continue;
            }
            let present: Vec<String> = value
                .leaves()
                .map(Value::text)
                .collect();
            let all: Vec<String> = row
                .values
                .get(&shape.name)
                .map(|all| {
                    all.leaves()
                        .map(Value::text)
                        .collect()
                })
                .unwrap_or_default();
            let (keys, hues): (Vec<String>, Vec<Rgb>) = all
                .into_iter()
                .enumerate()
                .filter(|(_, key)| present.contains(key))
                .map(|(place, key)| {
                    let named = plot
                        .colours
                        .get(&key)
                        .and_then(|hue| hue.parse().ok());
                    let hue = named.unwrap_or(colours[place % colours.len()]);
                    (key, hue)
                })
                .unzip();
            let count = keys.len();
            let keys = figure.scale(scale::ordinal(keys, hues));
            scales.insert(shape.name.clone(), (keys, count));
        }
        Colours { scales }
    }

    /// Returns the scale of the key in the column `name`.
    pub(crate) fn get(
        &self,
        name: &str,
    ) -> Option<Keys> {
        self.scales
            .get(name)
            .map(|(keys, _)| *keys)
    }

    /// Places a legend of each key, titled with its column, where `place` says.
    pub(crate) fn legends(
        &self,
        place: Legend,
        figure: &mut Figure<'static>,
    ) {
        for (name, (keys, count)) in &self.scales {
            let keyed = legend(*keys).title(name.to_string());
            match (place, corner(place)) {
                (Legend::None, _) => {}
                (Legend::Auto, _) if *count < 2 => {}
                (_, Some(inset)) => {
                    figure
                        .panel(0, 0)
                        .legend(inset, keyed);
                }
                (Legend::Below, _) => {
                    figure.legend(Slot::Bottom, keyed);
                }
                _ => {
                    figure.legend(Slot::Right, keyed);
                }
            }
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
