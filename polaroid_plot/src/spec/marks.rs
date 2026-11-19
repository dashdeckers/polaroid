//! The marks a layer draws, each with the channels it is drawn of and its look.

use polars::prelude::Expr;
use schemars::JsonSchema;
use serde::Deserialize;

/// One layer of a figure: a mark and what it is drawn of.
#[derive(Clone, Deserialize, JsonSchema)]
#[serde(tag = "mark", rename_all = "snake_case")]
pub enum Layer {
    Line(Line),
    Dots(Dots),
    Rect(Rect),
    RuleX(RuleX),
    RuleY(RuleY),
    Cells(Cells),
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
    pub colour: Option<Expr>,
    /// A line for each value, in one colour.
    #[serde(default)]
    pub series: Option<Expr>,
    /// The values each point shows under the cursor.
    #[serde(default)]
    pub tip: Vec<Expr>,
    /// The colour of the whole layer, as CSS writes it, where it has no `colour`.
    #[serde(default)]
    pub hue: Option<String>,
    /// From 0, unseen, to 1, opaque.
    #[serde(default)]
    pub opacity: Option<f64>,
    /// The width of the line in pixels; the theme's if left out.
    #[serde(default)]
    pub width: Option<f64>,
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
    pub colour: Option<Expr>,
    /// The values each item shows under the cursor.
    #[serde(default)]
    pub tip: Vec<Expr>,
    /// The colour of the whole layer, as CSS writes it, where it has no `colour`.
    #[serde(default)]
    pub hue: Option<String>,
    /// From 0, unseen, to 1, opaque.
    #[serde(default)]
    pub opacity: Option<f64>,
}

/// A rectangle from `x` to `x2` and from `y` to `y2`.
#[derive(Clone, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Rect {
    /// The place across of each item.
    pub x: Expr,
    /// The other end across of each item.
    pub x2: Expr,
    /// The place up of each item.
    #[serde(default)]
    pub y: Option<Expr>,
    /// The other end up of each item.
    #[serde(default)]
    pub y2: Option<Expr>,
    /// A colour for each value of text, with a legend.
    #[serde(default)]
    pub colour: Option<Expr>,
    /// The values each item shows under the cursor.
    #[serde(default)]
    pub tip: Vec<Expr>,
    /// The colour of the whole layer, as CSS writes it, where it has no `colour`.
    #[serde(default)]
    pub hue: Option<String>,
    /// From 0, unseen, to 1, opaque.
    #[serde(default)]
    pub opacity: Option<f64>,
}

/// A line down the whole plot area at each `x`.
#[derive(Clone, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RuleX {
    /// The place across of each item.
    pub x: Expr,
    /// The colour of the whole layer, as CSS writes it, where it has no `colour`.
    #[serde(default)]
    pub hue: Option<String>,
    /// The width of the line in pixels; the theme's if left out.
    #[serde(default)]
    pub width: Option<f64>,
    /// The lengths of dash and gap in pixels; solid if left out.
    #[serde(default)]
    pub dash: Vec<f64>,
}

/// A line across the whole plot area at each `y`.
#[derive(Clone, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RuleY {
    /// The place up of each item.
    pub y: Expr,
    /// The colour of the whole layer, as CSS writes it, where it has no `colour`.
    #[serde(default)]
    pub hue: Option<String>,
    /// The width of the line in pixels; the theme's if left out.
    #[serde(default)]
    pub width: Option<f64>,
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
    pub colour: Expr,
    /// The values each cell shows under the cursor.
    #[serde(default)]
    pub tip: Vec<Expr>,
}

impl Layer {
    /// Returns the channels that place the marks, by their names in the layer.
    pub fn positions<'a>(&'a self) -> Vec<(&'static str, &'a Expr)> {
        let optional = |name, expr: &'a Option<Expr>| {
            expr.as_ref()
                .map(|expr| (name, expr))
        };
        match self {
            Layer::Line(Line { x, y, .. })
            | Layer::Dots(Dots { x, y, .. })
            | Layer::Cells(Cells { x, y, .. }) => {
                vec![("x", x), ("y", y)]
            }
            Layer::Rect(rect) => [
                Some(("x", &rect.x)),
                Some(("x2", &rect.x2)),
                optional("y", &rect.y),
                optional("y2", &rect.y2),
            ]
            .into_iter()
            .flatten()
            .collect(),
            Layer::RuleX(rule) => vec![("x", &rule.x)],
            Layer::RuleY(rule) => vec![("y", &rule.y)],
        }
    }

    /// Returns the channel `colour`, if the layer has one.
    pub fn colour(&self) -> Option<&Expr> {
        match self {
            Layer::Line(line) => line.colour.as_ref(),
            Layer::Dots(dots) => dots.colour.as_ref(),
            Layer::Rect(rect) => rect.colour.as_ref(),
            Layer::Cells(cells) => Some(&cells.colour),
            Layer::RuleX(_) | Layer::RuleY(_) => None,
        }
    }

    /// Returns the channels that say what each mark says under the cursor.
    pub fn tip(&self) -> &[Expr] {
        match self {
            Layer::Line(line) => &line.tip,
            Layer::Dots(dots) => &dots.tip,
            Layer::Rect(rect) => &rect.tip,
            Layer::Cells(cells) => &cells.tip,
            Layer::RuleX(_) | Layer::RuleY(_) => &[],
        }
    }

    /// Returns the colour of the whole layer, as written.
    pub fn hue(&self) -> Option<&str> {
        match self {
            Layer::Line(Line { hue, .. })
            | Layer::Dots(Dots { hue, .. })
            | Layer::Rect(Rect { hue, .. })
            | Layer::RuleX(RuleX { hue, .. })
            | Layer::RuleY(RuleY { hue, .. }) => hue.as_deref(),
            Layer::Cells(_) => None,
        }
    }

    /// Returns the opacity of the layer, as written.
    pub fn opacity(&self) -> Option<f64> {
        match self {
            Layer::Line(Line { opacity, .. })
            | Layer::Dots(Dots { opacity, .. })
            | Layer::Rect(Rect { opacity, .. }) => *opacity,
            Layer::RuleX(_) | Layer::RuleY(_) | Layer::Cells(_) => None,
        }
    }
}
