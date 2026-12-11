//! The fields of the plot spec: what a plot draws, as data.

mod limit;
mod marks;
mod panel;
mod table;
mod view;

use std::collections::BTreeMap;

use polars::prelude::Expr;
use schemars::JsonSchema;
use serde::Deserialize;

pub use self::limit::Limit;
pub use self::marks::{Fillstyle, Layer, Mark, Marker};
pub use self::panel::{Axis, Fit, Panel, Scale, Share};
pub(crate) use self::panel::{GridAt, Placed, shared_by};
pub(crate) use self::table::Field;
pub use self::view::View;

/// Draws layers of marks from the rows of each figure into a column `plot` of pictures.
#[derive(Clone, Deserialize, JsonSchema)]
pub struct Plot {
    /// The rows of each figure: each row alone, or each group of rows.
    pub figures: Figures,
    /// The marks of a figure of one panel, each drawn over those before it.
    #[serde(default)]
    pub layers: Vec<Layer>,
    /// The panels of a figure of several, a list of rows of panels; `null` leaves a cell empty.
    #[serde(default)]
    #[schemars(extend("x-form" = { "group": "Panels" }))]
    pub panels: Vec<Vec<Option<Panel>>>,
    /// The share of the height of each row of `panels`, as matplotlib's `height_ratios`.
    #[serde(default)]
    #[schemars(extend("x-form" = { "group": "Panels" }))]
    pub height_ratios: Option<Vec<f64>>,
    /// The share of the width of each column of `panels`, as matplotlib's `width_ratios`.
    #[serde(default)]
    #[schemars(extend("x-form" = { "group": "Panels" }))]
    pub width_ratios: Option<Vec<f64>>,
    /// The title over each figure, one value a figure.
    #[serde(default)]
    pub title: Option<Expr>,
    /// A panel for each value, side by side.
    #[serde(default)]
    #[schemars(extend("x-form" = { "group": "Panels" }))]
    pub facet: Option<Expr>,
    /// A row of panels for each value.
    #[serde(default)]
    #[schemars(extend("x-form" = { "group": "Panels" }))]
    pub facet_rows: Option<Expr>,
    /// The count of panels of `facet` in a row before the next row, as seaborn's `col_wrap`.
    #[serde(default)]
    #[schemars(extend("x-form" = { "group": "Panels" }))]
    pub col_wrap: Option<usize>,
    /// The panels of one x scale, as matplotlib's `sharex`; all for a facet if left out, else none.
    #[serde(default)]
    #[schemars(extend("x-form" = { "group": "Panels" }))]
    pub sharex: Option<Share>,
    /// The panels of one y scale, as matplotlib's `sharey`; all for a facet if left out, else none.
    #[serde(default)]
    #[schemars(extend("x-form" = { "group": "Panels" }))]
    pub sharey: Option<Share>,
    /// The horizontal axis of a figure of one panel.
    #[serde(default)]
    #[schemars(extend("x-form" = { "group": "Axes" }))]
    pub x_axis: Axis,
    /// The vertical axis of a figure of one panel.
    #[serde(default)]
    #[schemars(extend("x-form" = { "group": "Axes" }))]
    pub y_axis: Axis,
    /// The colour bar of a hue of numbers in every panel without a `colour_axis` of its own.
    #[serde(default)]
    #[schemars(extend("x-form" = { "group": "Axes" }))]
    pub colour_axis: ColourAxis,
    /// The colours of the values of a `hue` of text, by the place of each value.
    #[serde(default)]
    #[schemars(extend("x-form" = { "group": "Colours" }))]
    pub palette: Palette,
    /// The colour of each value named, as CSS writes it; the other values take the palette's.
    #[serde(default)]
    #[schemars(extend("x-form" = { "group": "Colours" }))]
    pub colours: BTreeMap<String, String>,
    /// The colours of a hue of numbers, from the least to the greatest.
    #[serde(default)]
    #[schemars(extend("x-form" = { "group": "Colours" }))]
    pub ramp: Ramp,
    /// The place of the legend of each `hue`.
    #[serde(default)]
    #[schemars(extend("x-form" = { "group": "Colours" }))]
    pub legend: Legend,
    /// The style of the figure, seaborn's `ticks` if left out.
    #[serde(default)]
    #[schemars(extend("x-form" = { "group": "Picture" }))]
    pub theme: Theme,
    /// The width of each picture in pixels of the figure; a PNG has two pixels to each.
    #[serde(default = "width")]
    #[schemars(extend("x-form" = { "group": "Picture" }))]
    pub width: f64,
    /// The height of each picture in pixels of the figure.
    #[serde(default = "height")]
    #[schemars(extend("x-form" = { "group": "Picture", "beside": true }))]
    pub height: f64,
    /// The format of each picture, `png` if left out.
    #[serde(default)]
    #[schemars(extend("x-form" = { "group": "Picture" }))]
    pub format: Format,
    /// The part of each figure that is drawn, all of it if left out.
    #[serde(default)]
    #[schemars(extend("x-form" = { "group": "Picture" }))]
    pub view: View,
    /// Adds a column `hover` of JSON: where each panel and each point is in its picture, each
    /// place along the width and the height from 0 to 1, and what the point says: the value of
    /// each of its positions, then of each `tip`.
    #[serde(default)]
    #[schemars(extend("x-form" = { "group": "Picture" }))]
    pub hover: bool,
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

/// The colour bar of a hue of numbers, which spans every number of the frame without limits.
#[derive(Clone, Default, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ColourAxis {
    /// The title of the bar; if left out, the panel's title for a panel's own bar, else the name
    /// of the hue's column.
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

/// A palette of colours for the values of a `hue` of text.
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

/// The format of each picture in the column `plot`.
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
