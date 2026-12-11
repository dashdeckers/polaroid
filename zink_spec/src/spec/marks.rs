//! A layer: its mark and its fields, and the marker of a dot.

use polars::prelude::Expr;
use schemars::JsonSchema;
use serde::Deserialize;
use strum::IntoStaticStr;

/// One layer of a figure: a mark and what it is drawn of; the mark's row says the fields it takes.
#[derive(Clone, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Layer {
    /// The mark drawn at each item, which decides the fields the layer takes.
    pub mark: Mark,
    /// The place across of each item.
    #[serde(default)]
    #[schemars(extend("x-form" = { "group": "Position" }))]
    pub x: Option<Expr>,
    /// The other end across of each item, after `x`.
    #[serde(default)]
    #[schemars(extend("x-form" = { "group": "Position" }))]
    pub x2: Option<Expr>,
    /// The place up of each item.
    #[serde(default)]
    #[schemars(extend("x-form" = { "group": "Position" }))]
    pub y: Option<Expr>,
    /// The other end up of each item, after `y`.
    #[serde(default)]
    #[schemars(extend("x-form" = { "group": "Position" }))]
    pub y2: Option<Expr>,
    /// A colour for each value: of text with a legend, or, for dots, lines, segments and cells, a
    /// number along the ramp and a colour bar.
    #[serde(default)]
    #[schemars(extend("x-form" = { "group": "Split" }))]
    pub hue: Option<Expr>,
    /// A line for each value, in one colour.
    #[serde(default)]
    #[schemars(extend("x-form" = { "group": "Split" }))]
    pub series: Option<Expr>,
    /// The values each item shows under the cursor.
    #[serde(default)]
    pub tip: Vec<Expr>,
    /// The colour of the whole layer, as CSS writes it; refused beside a `hue`.
    #[serde(default)]
    #[schemars(extend("x-form" = { "group": "Look" }))]
    pub colour: Option<String>,
    /// From 0, unseen, to 1, opaque.
    #[serde(default)]
    #[schemars(extend("x-form" = { "group": "Look" }))]
    pub opacity: Option<f64>,
    /// The width of the line or rule in pixels; the theme's if left out.
    #[serde(default)]
    #[schemars(extend("x-form" = { "group": "Look" }))]
    pub linewidth: Option<f64>,
    /// The lengths of dash and gap in pixels; solid if left out.
    #[serde(default)]
    #[schemars(extend("x-form" = { "group": "Look" }))]
    pub dash: Vec<f64>,
    /// The width of each dot in pixels; the theme's if left out.
    #[serde(default)]
    #[schemars(extend("x-form" = { "group": "Look" }))]
    pub size: Option<f64>,
    /// A marker for each value, in the order of d3's symbols, the same in every figure.
    #[serde(default)]
    #[schemars(extend("x-form" = { "group": "Split" }))]
    pub shape: Option<Expr>,
    /// The marker of every dot, a circle if left out; refused beside a `shape`.
    #[serde(default)]
    #[schemars(extend("x-form" = { "group": "Look" }))]
    pub marker: Option<Marker>,
    /// `none` draws the outline of each dot alone, as matplotlib's `fillstyle`; `full` if left out.
    #[serde(default)]
    #[schemars(extend("x-form" = { "group": "Look" }))]
    pub fillstyle: Option<Fillstyle>,
    /// Marks of the values of a `hue` side by side at each x, as seaborn's `dodge`; on for bars.
    #[serde(default)]
    #[schemars(extend("x-form" = { "group": "Split" }))]
    pub dodge: Option<bool>,
    /// A group for each name on x, labelled once under its run of names.
    #[serde(default)]
    #[schemars(extend("x-form" = { "group": "Split" }))]
    pub x_group: Option<Expr>,
}

/// The mark a layer draws.
#[derive(Clone, Copy, PartialEq, Eq, Deserialize, JsonSchema, IntoStaticStr)]
#[serde(rename_all = "snake_case")]
#[strum(serialize_all = "snake_case")]
pub enum Mark {
    /// A line through the points of each series.
    Line,
    /// A dot at each point.
    Dots,
    /// A rectangle from `x` to `x2` and `y` to `y2`; without one pair, the whole width or height.
    Rect,
    /// A line down the plot area at each `x`, from `y` to `y2` or over the whole height.
    RuleX,
    /// A line across the plot area at each `y`, from `x` to `x2` or over the whole width.
    RuleY,
    /// A cell of an even grid at each point, coloured along the ramp by its number.
    Cells,
    /// A bar from 0 to `y` at each `x`, a name or a number, as matplotlib's `bar`.
    Bar,
    /// A straight line from (`x`, `y`) to (`x2`, `y2`) at each item.
    Segment,
}

/// A marker of a dot, by the name of d3's symbol.
#[derive(Clone, Copy, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Marker {
    Circle,
    Cross,
    Diamond,
    Square,
    Star,
    Triangle,
    Wye,
    Plus,
    Times,
}

/// The inside of a marker, as matplotlib's `fillstyle`: `full` or `none`.
#[derive(Clone, Copy, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Fillstyle {
    Full,
    None,
}
