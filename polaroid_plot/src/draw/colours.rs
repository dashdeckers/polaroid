//! The colours of each `hue`, the same in every figure: of keys or along a ramp.

use std::collections::BTreeMap;

use polars::prelude::PlSmallStr;
use zink_d3::color::Rgb;
use zink_d3::scale::{self, Ordinal};
use zink_figure::scale::ScaleRef;
use zink_figure::{Figure, theme};

use super::Row;
use super::legends::drawn;
use super::ramp::{Ramped, ramp};
use crate::shapes::{Shape, Shapes};
use crate::spec::{ColourAxis, Field, Palette, Plot};
use crate::valid::colour_of;
use crate::value::Value;

/// The row and the column of the panel whose layers first have a hue.
type Cell = (usize, usize);

/// A colour scale of a figure, from text keys to colours.
pub(crate) type Keys = ScaleRef<Ordinal<String, Rgb>>;

/// The scale of each `hue` by its column: the drawn keys, how many are present, or a ramp.
pub(crate) struct Colours {
    pub(super) scales: BTreeMap<PlSmallStr, (Keys, Vec<String>, usize, Cell)>,
    pub(super) ramps: BTreeMap<(PlSmallStr, Option<Cell>), Bar>,
}

/// A ramp with the panel whose layers first have its hue, its colour axis and its bar's title.
type Bar = (Ramped, Cell, ColourAxis, String);

/// Returns the colours of `palette`, in order.
pub(crate) fn palette(palette: Palette) -> &'static [Rgb] {
    match palette {
        Palette::Tab10 => &zink_palette::CATEGORY10,
        Palette::Colorblind => &zink_palette::COLORBLIND,
        Palette::Deep => &zink_palette::DEEP,
        Palette::Muted => &theme::palette::MUTED,
        Palette::Pastel => &theme::palette::PASTEL,
        Palette::Bright => &theme::palette::BRIGHT,
        Palette::Dark => &theme::palette::DARK,
    }
}

impl Colours {
    /// Makes a scale in `figure` of each hue: a ramp of numbers, or the keys of text in `row`.
    pub(crate) fn new(
        plot: &Plot,
        shapes: &Shapes,
        row: &Row,
        figure: &mut Figure<'static>,
    ) -> Colours {
        let mut colours = Colours {
            scales: BTreeMap::new(),
            ramps: BTreeMap::new(),
        };
        for (hue, cell) in shapes
            .layers
            .iter()
            .filter_map(|layer| {
                Some((
                    layer
                        .named
                        .get(&Field::Hue)?,
                    layer.cell,
                ))
            })
        {
            match hue.numbers {
                true => colours.ramped(plot, shapes, row, (hue, cell), figure),
                false => colours.keyed(plot, shapes, row, (hue, cell), figure),
            }
        }
        colours
    }

    /// Makes the ramp of `hue`, first in the panel at `cell`: one for each colour axis it is on.
    fn ramped(
        &mut self,
        plot: &Plot,
        shapes: &Shapes,
        row: &Row,
        (hue, cell): (&Shape, Cell),
        figure: &mut Figure<'static>,
    ) {
        let own = shapes
            .grid
            .iter()
            .find(|panel| panel.cell == cell)
            .and_then(|panel| {
                Some((
                    panel,
                    panel
                        .args
                        .colour_axis
                        .as_ref()?,
                ))
            });
        let id = (hue.name.clone(), own.map(|_| cell));
        if self
            .ramps
            .contains_key(&id)
        {
            return;
        }
        let panel_title = own
            .and_then(|(panel, _)| {
                row.value(
                    panel
                        .title
                        .as_ref()?,
                )
            })
            .map(|title| title.text());
        let axis = own
            .map_or(&plot.colour_axis, |(_, axis)| axis)
            .clone();
        let title = axis
            .label
            .clone()
            .or(panel_title)
            .unwrap_or_else(|| hue.name.to_string());
        let ramp = ramp(plot.ramp, &axis, row.key(hue, true), figure);
        self.ramps
            .insert(id, (ramp, cell, axis, title));
    }

    /// Makes the scale of the keys of `hue` present in `row`, coloured by their place in the frame.
    fn keyed(
        &mut self,
        plot: &Plot,
        shapes: &Shapes,
        row: &Row,
        (hue, cell): (&Shape, Cell),
        figure: &mut Figure<'static>,
    ) {
        if self
            .scales
            .contains_key(&hue.name)
        {
            return;
        }
        let texts = |value: Option<&Value>| -> Vec<String> {
            value
                .into_iter()
                .flat_map(Value::leaves)
                .map(Value::text)
                .collect()
        };
        let present = texts(
            row.value(hue)
                .map(AsRef::as_ref),
        );
        let (keys, hues): (Vec<String>, Vec<Rgb>) = texts(row.key(hue, false))
            .into_iter()
            .zip(
                palette(plot.palette)
                    .iter()
                    .cycle(),
            )
            .filter(|(key, _)| present.contains(key))
            .map(|(key, colour)| {
                let named = plot
                    .colours
                    .get(&key)
                    .and_then(|named| colour_of(named).ok());
                (key, named.unwrap_or(*colour))
            })
            .unzip();
        let drawn = drawn(shapes, &hue.name, row);
        let (listed, listed_hues): (Vec<String>, Vec<Rgb>) = keys
            .iter()
            .cloned()
            .zip(hues.iter().copied())
            .filter(|(key, _)| drawn.contains(key))
            .unzip();
        let count = keys.len();
        let keys = figure.scale(scale::ordinal(listed.clone(), listed_hues));
        self.scales
            .insert(hue.name.clone(), (keys, listed, count, cell));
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
}
