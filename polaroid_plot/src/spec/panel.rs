//! A panel of a figure: its layers and its two axes, written alone or in a grid of `panels`.

use schemars::JsonSchema;
use serde::Deserialize;

use super::{Layer, Plot};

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
}

/// One axis: its label, its ends, its kind, how it fits, how its ticks are written.
#[derive(Clone, Default, PartialEq, Deserialize, JsonSchema)]
pub struct Axis {
    /// The label; the name of the first column on the axis if left out.
    #[serde(default)]
    pub label: Option<String>,
    /// The two ends of the axis; it fits what is drawn if left out.
    #[serde(default)]
    pub limits: Option<[f64; 2]>,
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

/// A panel of a figure at its cell of the grid and its place in the args, such as `/panels/1/0`.
pub(crate) struct Placed<'p> {
    /// The place in the args, empty for the top-level panel.
    pub at: String,
    /// The row and the column of the grid.
    pub cell: (usize, usize),
    /// The marks of the panel.
    pub layers: &'p [Layer],
    /// The horizontal axis of the panel.
    pub x_axis: &'p Axis,
    /// The vertical axis of the panel.
    pub y_axis: &'p Axis,
}

impl Plot {
    /// Returns each panel of the figure row by row; the top-level `layers` are one panel at (0, 0).
    pub(crate) fn grid(&self) -> Vec<Placed<'_>> {
        if self
            .panels
            .is_empty()
        {
            return vec![Placed {
                at: String::new(),
                cell: (0, 0),
                layers: &self.layers,
                x_axis: &self.x_axis,
                y_axis: &self.y_axis,
            }];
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
                    grid.push(Placed {
                        at: format!("/panels/{r}/{c}"),
                        cell: (r, c),
                        layers: &panel.layers,
                        x_axis: &panel.x_axis,
                        y_axis: &panel.y_axis,
                    });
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
