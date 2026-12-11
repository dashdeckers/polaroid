//! A panel of a figure: its layers and its two axes, written alone or in a grid of `panels`.

use polars::prelude::Expr;
use schemars::JsonSchema;
use serde::Deserialize;

use super::{ColourAxis, Layer, Limit, Plot};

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
    /// The colour bar of a hue of numbers in this panel alone: its own ends, kind, title and
    /// format; its colours are the plot's `ramp`.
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
    /// The label; if left out, the name of the column on the axis of the first line or dots
    /// layer, else of the first layer.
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

/// Returns the row and the column that share the scale at (`r`, `c`); none means every one.
pub(crate) fn shared_by(
    given: Option<Share>,
    every: bool,
    (r, c): GridAt,
) -> (Option<usize>, Option<usize>) {
    match given.unwrap_or(Share::All(every)) {
        Share::All(true) => (None, None),
        Share::All(false) => (Some(r), Some(c)),
        Share::Row => (Some(r), None),
        Share::Col => (None, Some(c)),
    }
}

/// A panel with its place in the spec, such as `/panels/1/0`, and its row and column.
pub(crate) type Placed = (String, GridAt, Panel);

/// The row and the column of a panel in `panels`.
pub(crate) type GridAt = (usize, usize);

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
