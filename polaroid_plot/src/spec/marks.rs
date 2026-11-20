//! The marks a layer draws, each with the channels it is drawn of and its look.

use polars::prelude::Expr;
use schemars::JsonSchema;
use serde::de::Error;
use serde::{Deserialize, Deserializer};
use serde_json::{Map, Value, from_value};

/// One layer of a figure: a mark and what it is drawn of.
#[derive(Clone, JsonSchema)]
#[serde(tag = "mark", rename_all = "snake_case")]
pub enum Layer {
    Line(Line),
    Dots(Dots),
    Rect(Rect),
    RuleX(RuleX),
    RuleY(RuleY),
    Cells(Cells),
}

/// The mark of a layer, read apart from its fields.
#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
enum Mark {
    Line,
    Dots,
    Rect,
    RuleX,
    RuleY,
    Cells,
}

/// A layer as written, its fields kept as JSON, in which an integer literal of Polars stays whole.
#[derive(Deserialize)]
#[serde(expecting = "internally tagged enum Layer")]
struct Tagged {
    mark: Mark,
    #[serde(flatten)]
    fields: Map<String, Value>,
}

impl<'de> Deserialize<'de> for Layer {
    /// Reads the mark, then its fields from JSON, not from serde's buffer, which has no i128.
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let Tagged { mark, fields } = Tagged::deserialize(deserializer)?;
        let fields = Value::Object(fields);
        match mark {
            Mark::Line => from_value(fields).map(Self::Line),
            Mark::Dots => from_value(fields).map(Self::Dots),
            Mark::Rect => from_value(fields).map(Self::Rect),
            Mark::RuleX => from_value(fields).map(Self::RuleX),
            Mark::RuleY => from_value(fields).map(Self::RuleY),
            Mark::Cells => from_value(fields).map(Self::Cells),
        }
        .map_err(D::Error::custom)
    }
}

/// A line through the points of each series.
#[derive(Clone, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Line {
    /// The place across of each item.
    pub x: Expr,
    /// The place up of each item.
    pub y: Expr,
    /// A line in its own colour for each value, with a legend.
    #[serde(default)]
    pub hue: Option<Expr>,
    /// A line for each value, in one colour.
    #[serde(default)]
    pub series: Option<Expr>,
    /// The values each point shows under the cursor.
    #[serde(default)]
    pub tip: Vec<Expr>,
    /// The colour of the whole layer, as CSS writes it, where it has no `hue`.
    #[serde(default)]
    pub colour: Option<String>,
    /// From 0, unseen, to 1, opaque.
    #[serde(default)]
    pub opacity: Option<f64>,
    /// The width of the line in pixels; the theme's if left out.
    #[serde(default)]
    pub linewidth: Option<f64>,
    /// The lengths of dash and gap in pixels; solid if left out.
    #[serde(default)]
    pub dash: Vec<f64>,
}

/// A dot at each point.
#[derive(Clone, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Dots {
    /// The place across of each item.
    pub x: Expr,
    /// The place up of each item.
    pub y: Expr,
    /// A colour for each value of text, with a legend.
    #[serde(default)]
    pub hue: Option<Expr>,
    /// The values each item shows under the cursor.
    #[serde(default)]
    pub tip: Vec<Expr>,
    /// The colour of the whole layer, as CSS writes it, where it has no `hue`.
    #[serde(default)]
    pub colour: Option<String>,
    /// From 0, unseen, to 1, opaque.
    #[serde(default)]
    pub opacity: Option<f64>,
}

/// A rectangle from `x` to `x2` and from `y` to `y2`; without one pair, over the whole plot.
#[derive(Clone, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Rect {
    /// The place across of each item; the whole width if left out with `x2`.
    #[serde(default)]
    pub x: Option<Expr>,
    /// The other end across of each item.
    #[serde(default)]
    pub x2: Option<Expr>,
    /// The place up of each item; the whole height if left out with `y2`.
    #[serde(default)]
    pub y: Option<Expr>,
    /// The other end up of each item.
    #[serde(default)]
    pub y2: Option<Expr>,
    /// A colour for each value of text, with a legend.
    #[serde(default)]
    pub hue: Option<Expr>,
    /// The values each item shows under the cursor.
    #[serde(default)]
    pub tip: Vec<Expr>,
    /// The colour of the whole layer, as CSS writes it, where it has no `hue`.
    #[serde(default)]
    pub colour: Option<String>,
    /// From 0, unseen, to 1, opaque.
    #[serde(default)]
    pub opacity: Option<f64>,
}

/// A line down the plot area at each `x`, from `y` to `y2` or over the whole height.
#[derive(Clone, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RuleX {
    /// The place across of each item.
    pub x: Expr,
    /// The start of the line up; the whole height if left out with `y2`.
    #[serde(default)]
    pub y: Option<Expr>,
    /// The end of the line up.
    #[serde(default)]
    pub y2: Option<Expr>,
    /// The colour of every rule of the layer, as CSS writes it.
    #[serde(default)]
    pub colour: Option<String>,
    /// The width of the line in pixels; the theme's if left out.
    #[serde(default)]
    pub linewidth: Option<f64>,
    /// The lengths of dash and gap in pixels; solid if left out.
    #[serde(default)]
    pub dash: Vec<f64>,
}

/// A line across the plot area at each `y`, from `x` to `x2` or over the whole width.
#[derive(Clone, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RuleY {
    /// The place up of each item.
    pub y: Expr,
    /// The start of the line across; the whole width if left out with `x2`.
    #[serde(default)]
    pub x: Option<Expr>,
    /// The end of the line across.
    #[serde(default)]
    pub x2: Option<Expr>,
    /// The colour of every rule of the layer, as CSS writes it.
    #[serde(default)]
    pub colour: Option<String>,
    /// The width of the line in pixels; the theme's if left out.
    #[serde(default)]
    pub linewidth: Option<f64>,
    /// The lengths of dash and gap in pixels; solid if left out.
    #[serde(default)]
    pub dash: Vec<f64>,
}

/// A cell of an even grid at each point, coloured along the ramp by its number.
#[derive(Clone, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Cells {
    /// The place across of each cell, on an even grid.
    pub x: Expr,
    /// The place up of each cell, on an even grid.
    pub y: Expr,
    /// The number of each cell, a colour along the ramp.
    pub hue: Expr,
    /// The values each cell shows under the cursor.
    #[serde(default)]
    pub tip: Vec<Expr>,
}
