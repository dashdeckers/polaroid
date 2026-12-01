//! The colours of each `hue`, the same in every figure: of texts or along a ramp.

use std::collections::BTreeMap;

use polars::prelude::PlSmallStr;
use zink_d3::color::Rgb;
use zink_d3::scale::{self, Ordinal};
use zink_figure::scale::ScaleRef;
use zink_figure::{Figure, theme};

use super::Row;
use super::legends::drawn_hues;
use super::ramp::{RampScale, ramp};
use crate::columns::{Channel, Columns};
use crate::spec::{ColourAxis, Field, GridAt, Palette, Plot};
use crate::valid::colour_of;
use crate::value::Value;

/// A colour scale of a figure, from the texts of a hue to colours.
pub(crate) type Hues = ScaleRef<Ordinal<String, Rgb>>;

/// The scale of each `hue` by its column: its texts listed and how many are present, or a ramp.
pub(crate) struct Colours {
    pub(super) scales: BTreeMap<PlSmallStr, (Hues, Vec<String>, usize, GridAt)>,
    pub(super) ramps: BTreeMap<(PlSmallStr, Option<GridAt>), ColourBar>,
}

/// A ramp, the panel its colour bar is placed in, its colour axis, and the bar's title.
type ColourBar = (RampScale, GridAt, ColourAxis, String);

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
    /// Makes a scale in `figure` of each hue: a ramp of numbers, or its texts in `row`.
    pub(crate) fn new(
        plot: &Plot,
        columns: &Columns,
        row: &Row,
        figure: &mut Figure<'static>,
    ) -> Colours {
        let mut colours = Colours {
            scales: BTreeMap::new(),
            ramps: BTreeMap::new(),
        };
        for (hue, grid_at) in columns
            .layers
            .iter()
            .filter_map(|layer| {
                Some((
                    layer
                        .fields
                        .get(&Field::Hue)?,
                    layer.grid_at,
                ))
            })
        {
            match hue.of_numbers {
                true => colours.add_ramp(plot, columns, row, (hue, grid_at), figure),
                false => colours.add_hues(plot, columns, row, (hue, grid_at), figure),
            }
        }
        colours
    }

    /// Makes the ramp of `hue`, first in the panel at `grid_at`: one for each colour axis it is on.
    fn add_ramp(
        &mut self,
        plot: &Plot,
        columns: &Columns,
        row: &Row,
        (hue, grid_at): (&Channel, GridAt),
        figure: &mut Figure<'static>,
    ) {
        let own = columns
            .grid
            .iter()
            .find(|panel| panel.grid_at == grid_at)
            .and_then(|panel| {
                Some((
                    panel,
                    panel
                        .args
                        .colour_axis
                        .as_ref()?,
                ))
            });
        let id = (hue.name.clone(), own.map(|_| grid_at));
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
        let ramp = ramp(plot.ramp, &axis, row.kept(hue, true), figure);
        self.ramps
            .insert(id, (ramp, grid_at, axis, title));
    }

    /// Makes the scale of the texts of `hue` in `row`, each coloured by its place in the frame.
    fn add_hues(
        &mut self,
        plot: &Plot,
        columns: &Columns,
        row: &Row,
        (hue, grid_at): (&Channel, GridAt),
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
        let in_row = texts(
            row.value(hue)
                .map(AsRef::as_ref),
        );
        let (present, colours): (Vec<String>, Vec<Rgb>) = texts(row.kept(hue, false))
            .into_iter()
            .zip(
                palette(plot.palette)
                    .iter()
                    .cycle(),
            )
            .filter(|(text, _)| in_row.contains(text))
            .map(|(text, colour)| {
                let named = plot
                    .colours
                    .get(&text)
                    .and_then(|named| colour_of(named).ok());
                (text, named.unwrap_or(*colour))
            })
            .unzip();
        let drawn_hues = drawn_hues(columns, &hue.name, row);
        let (listed, listed_colours): (Vec<String>, Vec<Rgb>) = present
            .iter()
            .cloned()
            .zip(
                colours
                    .iter()
                    .copied(),
            )
            .filter(|(text, _)| drawn_hues.contains(text))
            .unzip();
        let count = present.len();
        let hues = figure.scale(scale::ordinal(listed.clone(), listed_colours));
        self.scales
            .insert(hue.name.clone(), (hues, listed, count, grid_at));
    }

    /// Returns the scale of the texts of the hue in the column `name`.
    pub(crate) fn get(
        &self,
        name: &str,
    ) -> Option<Hues> {
        self.scales
            .get(name)
            .map(|(hues, ..)| *hues)
    }

    /// Returns the ramp of the numbers in the column `name` in the panel at `grid_at`.
    pub(crate) fn ramp(
        &self,
        name: &str,
        grid_at: GridAt,
    ) -> Option<RampScale> {
        let name = PlSmallStr::from(name);
        self.ramps
            .get(&(name.clone(), Some(grid_at)))
            .or_else(|| {
                self.ramps
                    .get(&(name, None))
            })
            .map(|(ramp, ..)| *ramp)
    }
}
