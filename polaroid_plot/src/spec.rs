//! The plot spec: what a `plot` node draws, as data in its args.

mod channels;
mod marks;

use std::collections::BTreeMap;

use polars::prelude::Expr;
use schemars::JsonSchema;
use serde::Deserialize;

pub use self::marks::Layer;
pub(crate) use self::marks::Rect;

/// Draws layers of marks from the rows of each figure, into a column `plot` of images.
#[derive(Clone, Deserialize, JsonSchema)]
pub struct Plot {
    /// The rows of each figure: each row alone, or each group of rows.
    pub figures: Figures,
    /// The marks, each drawn over those before it.
    pub layers: Vec<Layer>,
    /// The title over each figure, one value a figure.
    #[serde(default)]
    pub title: Option<Expr>,
    /// A panel for each value, side by side, all on the same axes.
    #[serde(default)]
    pub facet: Option<Expr>,
    /// A row of panels for each value, all on the same axes.
    #[serde(default)]
    pub facet_rows: Option<Expr>,
    /// The horizontal axis.
    #[serde(default)]
    pub x_axis: Axis,
    /// The vertical axis.
    #[serde(default)]
    pub y_axis: Axis,
    /// The colour bar of a hue of numbers: its label, limits, kind and format; it fits all.
    #[serde(default)]
    pub colour_axis: ColourAxis,
    /// The colours of the values of a `hue` of text, by the place of each value.
    #[serde(default)]
    pub palette: Palette,
    /// The colour of each value named, as CSS writes it; the other values take the palette's.
    #[serde(default)]
    pub colours: BTreeMap<String, String>,
    /// The colours of a hue of numbers, from the least to the greatest.
    #[serde(default)]
    pub ramp: Ramp,
    /// The place of the legend of each `hue`.
    #[serde(default)]
    pub legend: Legend,
    /// The style of the figure, seaborn's `ticks` if left out.
    #[serde(default)]
    pub theme: Theme,
    /// The width of each image in pixels of the figure; a PNG has two pixels to each.
    #[serde(default = "width")]
    pub width: f64,
    /// The height of each image in pixels of the figure.
    #[serde(default = "height")]
    pub height: f64,
    /// The format of each image, `png` if left out.
    #[serde(default)]
    pub format: Format,
}

/// The rows a figure is drawn of.
#[derive(Clone, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Figures {
    /// Each row is a figure.
    Row,
    /// Each group of rows alike in the keys is a figure; with no keys, all rows are one.
    By(Vec<Expr>),
}

/// One axis: its label, its ends, its kind, how it fits, how its ticks are written.
#[derive(Clone, Default, Deserialize, JsonSchema)]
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

/// The colour bar of a hue of numbers, which spans every number of the frame without limits.
#[derive(Clone, Default, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ColourAxis {
    /// The title of the bar; the name of the hue's column if left out.
    #[serde(default)]
    pub label: Option<String>,
    /// The two ends of the ramp; every number of the frame if left out.
    #[serde(default)]
    pub limits: Option<[f64; 2]>,
    /// The kind of the ramp, `linear` if left out.
    #[serde(default)]
    pub scale: Scale,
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

/// A palette of colours for the values of a key.
#[derive(Clone, Copy, Default, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Palette {
    #[default]
    Tab10,
    Colorblind,
    Deep,
    Muted,
    Pastel,
    Bright,
    Dark,
}

/// A ramp of colours for numbers, as matplotlib names them.
#[derive(Clone, Copy, Default, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Ramp {
    #[default]
    Viridis,
    Magma,
    Inferno,
    Plasma,
}

/// The place of the legend; `auto` puts it at the right when it has two entries or more.
#[derive(Clone, Copy, Default, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Legend {
    #[default]
    Auto,
    Right,
    Below,
    TopLeft,
    TopRight,
    BottomLeft,
    BottomRight,
    None,
}

/// A style of figure of seaborn's, its name in snake case: `white_grid` for `whitegrid`.
#[derive(Clone, Copy, Default, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Theme {
    #[default]
    Ticks,
    White,
    WhiteGrid,
    Dark,
    DarkGrid,
}

/// The format of each image in the column `plot`.
#[derive(Clone, Copy, Default, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Format {
    #[default]
    Png,
    Svg,
}

/// Returns 640, the width of a figure in pixels when `width` is left out.
fn width() -> f64 {
    640.0
}

/// Returns 480, the height of a figure in pixels when `height` is left out.
fn height() -> f64 {
    480.0
}
