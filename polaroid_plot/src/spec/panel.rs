//! A panel of a figure: its layers and its two axes, written alone or in a grid of `panels`.

use std::fmt;

use polars::prelude::Expr;
use schemars::JsonSchema;
use serde::de::value::{MapAccessDeserializer, StrDeserializer};
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer};

use super::{ColourAxis, Layer, Plot};

/// One panel of a grid: its own marks and axes, which fit what it draws.
#[derive(Clone, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Panel {
    /// The marks, each drawn over those before it.
    pub layers: Vec<Layer>,
    /// The horizontal axis.
    #[serde(default)]
    pub x_axis: Axis,
    /// The vertical axis.
    #[serde(default)]
    pub y_axis: Axis,
    /// A facet for each value, side by side, the column of `panels` split for them.
    #[serde(default)]
    pub facet: Option<Expr>,
    /// A row of facets for each value, the row of `panels` split for them.
    #[serde(default)]
    pub facet_rows: Option<Expr>,
    /// The count of facets of `facet` in a row before the next row, as seaborn's `col_wrap`.
    #[serde(default)]
    pub col_wrap: Option<usize>,
    /// The title over the panel, one value a figure; a faceted panel is titled by its facets.
    #[serde(default)]
    pub title: Option<Expr>,
    /// The colour bar of a hue of numbers in this panel alone: its own ramp, ends and title.
    #[serde(default)]
    pub colour_axis: Option<ColourAxis>,
    /// The facets of one x scale, as seaborn's `sharex`; all if left out.
    #[serde(default)]
    pub sharex: Option<Share>,
    /// The facets of one y scale, as seaborn's `sharey`; all if left out.
    #[serde(default)]
    pub sharey: Option<Share>,
}

/// One axis: its label, its ends, its kind, how it fits, how its ticks are written.
#[derive(Clone, Default, PartialEq, Deserialize, JsonSchema)]
pub struct Axis {
    /// The label; the name of the first column on the axis if left out.
    #[serde(default)]
    pub label: Option<String>,
    /// The two ends, each a number or one value a figure; it fits what is drawn if left out.
    #[serde(default)]
    pub limits: Option<[Limit; 2]>,
    /// The kind of the axis, `linear` if left out.
    #[serde(default)]
    pub scale: Scale,
    /// The span of the axis without limits, `all` if left out.
    #[serde(default)]
    pub fit: Fit,
    /// The format of the ticks, a d3 format such as `.2f`.
    #[serde(default)]
    pub format: Option<String>,
}

/// An end of an axis: a number, or an expression of one value a figure, read from its row.
#[derive(Clone, PartialEq, JsonSchema)]
#[serde(untagged)]
#[schemars(rename = "AxisLimit")]
pub enum Limit {
    Number(f64),
    Expr(Expr),
}

impl Limit {
    /// Returns the number, if the limit is one.
    pub(crate) fn number(&self) -> Option<f64> {
        match self {
            Limit::Number(number) => Some(*number),
            Limit::Expr(_) => None,
        }
    }
}

impl<'de> Deserialize<'de> for Limit {
    /// Reads a number as a number and anything else as Polars' expression, buffering nothing.
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Limit, D::Error> {
        deserializer.deserialize_any(Read)
    }
}

/// Reads a limit from the args.
struct Read;

impl<'de> Visitor<'de> for Read {
    type Value = Limit;

    /// Names what a limit is.
    fn expecting(
        &self,
        formatter: &mut fmt::Formatter,
    ) -> fmt::Result {
        formatter.write_str("a number or a Polars expression")
    }

    /// Reads a float.
    fn visit_f64<E: Error>(
        self,
        number: f64,
    ) -> Result<Limit, E> {
        Ok(Limit::Number(number))
    }

    /// Reads an integer as the float it is.
    fn visit_i64<E: Error>(
        self,
        number: i64,
    ) -> Result<Limit, E> {
        Ok(Limit::Number(number as f64))
    }

    /// Reads an unsigned integer as the float it is.
    fn visit_u64<E: Error>(
        self,
        number: u64,
    ) -> Result<Limit, E> {
        Ok(Limit::Number(number as f64))
    }

    /// Reads an expression written as a text, such as `"Len"`.
    fn visit_str<E: Error>(
        self,
        text: &str,
    ) -> Result<Limit, E> {
        Expr::deserialize(StrDeserializer::new(text)).map(Limit::Expr)
    }

    /// Reads an expression written as an object.
    fn visit_map<A: MapAccess<'de>>(
        self,
        map: A,
    ) -> Result<Limit, A::Error> {
        Expr::deserialize(MapAccessDeserializer::new(map)).map(Limit::Expr)
    }
}

/// The kind of an axis of numbers.
#[derive(Clone, Copy, Default, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Scale {
    #[default]
    Linear,
    Log,
    Symlog,
    Sqrt,
}

/// The span of an axis without limits: every value, those in view of x, or seaborn's 2 % to 98 %.
#[derive(Clone, Copy, Default, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Fit {
    #[default]
    All,
    Visible,
    Robust,
}

/// The panels that share one scale: every one if true, none if false, or each row's or column's.
#[derive(Clone, Copy, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(
    rename_all = "snake_case",
    expecting = "`true`, `false`, `\"row\"` or `\"col\"`"
)]
pub enum Share {
    Row,
    Col,
    #[serde(untagged)]
    All(bool),
}

/// Returns the scale's key at `r`, `c` by `given`, else shared by `every`, alike where they share.
pub(crate) fn key(
    given: Option<Share>,
    every: bool,
    (r, c): (usize, usize),
) -> (Option<usize>, Option<usize>) {
    match given.unwrap_or(Share::All(every)) {
        Share::All(true) => (None, None),
        Share::All(false) => (Some(r), Some(c)),
        Share::Row => (Some(r), None),
        Share::Col => (None, Some(c)),
    }
}

/// A panel with its place in the args, such as `/panels/1/0`, and its row and column.
pub(crate) type Placed = (String, (usize, usize), Panel);

impl Plot {
    /// Returns each panel row by row; the top-level `layers` and axes are one panel at (0, 0).
    pub(crate) fn grid(&self) -> Vec<Placed> {
        if self
            .panels
            .is_empty()
        {
            let one = Panel {
                layers: self.layers.clone(),
                x_axis: self.x_axis.clone(),
                y_axis: self.y_axis.clone(),
                facet: self.facet.clone(),
                facet_rows: self
                    .facet_rows
                    .clone(),
                col_wrap: self.col_wrap,
                title: None,
                colour_axis: None,
                sharex: self.sharex,
                sharey: self.sharey,
            };
            return vec![(String::new(), (0, 0), one)];
        }
        let mut grid = Vec::new();
        for (r, row) in self
            .panels
            .iter()
            .enumerate()
        {
            for (c, panel) in row
                .iter()
                .enumerate()
            {
                if let Some(panel) = panel {
                    grid.push((format!("/panels/{r}/{c}"), (r, c), panel.clone()));
                }
            }
        }
        grid
    }

    /// Returns the number of cells of the widest row of `panels`.
    pub(crate) fn widest(&self) -> usize {
        self.panels
            .iter()
            .map(Vec::len)
            .max()
            .unwrap_or_default()
    }
}
