//! The colours of each `hue`, the same in every figure: of keys or along a ramp, and legends.

use std::collections::BTreeMap;

use polars::prelude::PlSmallStr;
use rustd3_core::color::Rgb;
use rustd3_core::scale::{self, Ordinal};
use rustd3_core::{format, scheme};
use rustd3_figure::colorbar::colorbar;
use rustd3_figure::layout::Cell as Drawn;
use rustd3_figure::legend::{Guide, Inset, Slot, Swatch, legend};
use rustd3_figure::scale::ScaleRef;
use rustd3_figure::{Figure, theme};

use super::Row;
use super::items::items;
use super::ramp::{Ramped, ramp};
use super::tracks::Tracks;
use crate::shapes::{Shape, Shapes};
use crate::spec::{ColourAxis, Legend, Palette, Plot};
use crate::valid::colour_of;
use crate::value::Value;

/// The row and the column of the panel whose layers first have a hue.
type Cell = (usize, usize);

/// A colour scale of a figure, from text keys to colours.
pub(crate) type Keys = ScaleRef<Ordinal<String, Rgb>>;

/// The scale of each `hue` by its column: the drawn keys, how many are present, or a ramp.
pub(crate) struct Colours {
    scales: BTreeMap<PlSmallStr, (Keys, Vec<String>, usize, Cell)>,
    ramps: BTreeMap<(PlSmallStr, Option<Cell>), Bar>,
}

/// A ramp with the panel whose layers first have its hue, its colour axis and its bar's title.
type Bar = (Ramped, Cell, ColourAxis, String);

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
        let grid = plot.grid();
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
            if shape.numbers {
                let own = grid
                    .iter()
                    .find(|(_, at, _)| *at == cell)
                    .and_then(|(_, _, panel)| {
                        panel
                            .colour_axis
                            .clone()
                    });
                let id = (
                    shape.name.clone(),
                    own.as_ref()
                        .map(|_| cell),
                );
                if ramps.contains_key(&id) {
                    continue;
                }
                let panel_title = grid
                    .iter()
                    .find(|(_, at, _)| *at == cell && own.is_some())
                    .and_then(|(place, ..)| {
                        shapes
                            .ones
                            .get(&format!("{place}/title"))
                    })
                    .and_then(|title| row.value(title))
                    .map(|title| title.text());
                let axis = own.unwrap_or_else(|| {
                    plot.colour_axis
                        .clone()
                });
                let title = axis
                    .label
                    .clone()
                    .or(panel_title)
                    .unwrap_or_else(|| {
                        shape
                            .name
                            .to_string()
                    });
                let ramp = ramp(plot.ramp, &axis, row.key(shape, true), figure);
                ramps.insert(id, (ramp, cell, axis, title));
                continue;
            }
            if scales.contains_key(&shape.name) {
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
            let drawn = drawn(shapes, &shape.name, row);
            let (listed, listed_hues): (Vec<String>, Vec<Rgb>) = keys
                .iter()
                .cloned()
                .zip(hues.iter().copied())
                .filter(|(key, _)| drawn.contains(key))
                .unzip();
            let count = keys.len();
            let keys = figure.scale(scale::ordinal(listed.clone(), listed_hues));
            scales.insert(shape.name.clone(), (keys, listed, count, cell));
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
            .map(|(keys, ..)| *keys)
    }

    /// Returns the ramp of the numbers in the column `name` in the panel at `cell`.
    pub(crate) fn ramp(
        &self,
        name: &str,
        cell: Cell,
    ) -> Option<Ramped> {
        let name = PlSmallStr::from(name);
        self.ramps
            .get(&(name.clone(), Some(cell)))
            .or_else(|| {
                self.ramps
                    .get(&(name, None))
            })
            .map(|(ramp, ..)| *ramp)
    }

    /// Places a legend of each key and a colour bar of each ramp, an inset in its first facet.
    pub(super) fn legends(
        &self,
        plot: &Plot,
        shapes: &Shapes,
        tracks: &Tracks,
        figure: &mut Figure<'static>,
    ) {
        for (name, (keys, listed, count, cell)) in &self.scales {
            let shown = (plot.legend != Legend::Auto || *count >= 2) && !listed.is_empty();
            let mut guide = legend(*keys).title(name.to_string());
            if marked(shapes, name) {
                guide = guide.glyph(Swatch::Dot);
            }
            placed(
                plot.legend,
                tracks.cell(*cell, (0, 0)),
                shown,
                guide,
                figure,
            );
        }
        for (ramp, cell, axis, title) in self.ramps.values() {
            let mut bar = colorbar(*ramp).title(title.clone());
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

/// Returns whether a layer of the hue `name` takes its markers from another column's `shape`.
fn marked(
    shapes: &Shapes,
    name: &str,
) -> bool {
    shapes
        .layers
        .iter()
        .any(|channels| {
            let column = |channel| {
                channels
                    .named
                    .get(channel)
                    .map(|shape: &Shape| shape.name.as_str())
            };
            column("hue") == Some(name) && column("shape").is_some_and(|shape| shape != name)
        })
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

/// Returns the values of the hue `name` at the items its layers draw, at numbers or names.
fn drawn(
    shapes: &Shapes,
    name: &str,
    row: &Row,
) -> Vec<String> {
    let mut drawn = Vec::new();
    for channels in shapes
        .layers
        .iter()
        .filter(|channels| {
            channels
                .named
                .get("hue")
                .is_some_and(|hue| hue.name == name)
        })
    {
        let split = shapes
            .facets
            .iter()
            .find(|split| split.1 == channels.cell);
        let Some(Ok(Some(items))) = split.map(|split| items(split, channels, row)) else {
            continue;
        };
        for path in items.paths() {
            if let (true, Some(text)) = (items.placed(path), items.text("hue", path)) {
                drawn.push(text);
            }
        }
    }
    drawn
}
