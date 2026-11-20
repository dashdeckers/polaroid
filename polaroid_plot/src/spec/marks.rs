//! A layer: its mark, its fields, and the table of the fields each mark takes and requires.

use polars::prelude::Expr;
use schemars::JsonSchema;
use serde::Deserialize;

/// One layer of a figure: a mark and what it is drawn of; the mark's row says the fields it takes.
#[derive(Clone, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Layer {
    /// The mark drawn at each item, which decides the fields the layer takes.
    pub mark: Mark,
    /// The place across of each item; where a `rule_y` or a `rect` starts across, with `x2`.
    #[serde(default)]
    pub x: Option<Expr>,
    /// The other end across of a `rule_y` or a `rect`; without both, they span the whole width.
    #[serde(default)]
    pub x2: Option<Expr>,
    /// The place up of each item; where a `rule_x` or a `rect` starts up, with `y2`.
    #[serde(default)]
    pub y: Option<Expr>,
    /// The other end up of a `rule_x` or a `rect`; without both, they span the whole height.
    #[serde(default)]
    pub y2: Option<Expr>,
    /// A colour for each value: of text with a legend, or for `cells` a number along the ramp.
    #[serde(default)]
    pub hue: Option<Expr>,
    /// A line for each value, in one colour.
    #[serde(default)]
    pub series: Option<Expr>,
    /// The values each item shows under the cursor.
    #[serde(default)]
    pub tip: Vec<Expr>,
    /// The colour of the whole layer, as CSS writes it, where it has no `hue`.
    #[serde(default)]
    pub colour: Option<String>,
    /// From 0, unseen, to 1, opaque.
    #[serde(default)]
    pub opacity: Option<f64>,
    /// The width of the line or rule in pixels; the theme's if left out.
    #[serde(default)]
    pub linewidth: Option<f64>,
    /// The lengths of dash and gap in pixels; solid if left out.
    #[serde(default)]
    pub dash: Vec<f64>,
}

/// The mark a layer draws.
#[derive(Clone, Copy, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Mark {
    /// A line through the points of each series.
    Line,
    /// A dot at each point.
    Dots,
    /// A rectangle from `x` to `x2` and from `y` to `y2`; without one pair, over the whole plot.
    Rect,
    /// A line down the plot area at each `x`, from `y` to `y2` or over the whole height.
    RuleX,
    /// A line across the plot area at each `y`, from `x` to `x2` or over the whole width.
    RuleY,
    /// A cell of an even grid at each point, coloured along the ramp by its number.
    Cells,
}

/// A field of a layer besides its mark, by which the table names it.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Field {
    X,
    X2,
    Y,
    Y2,
    Hue,
    Series,
    Tip,
    Colour,
    Opacity,
    Linewidth,
    Dash,
}

/// A mark's row of the table: its name, the fields it takes, its own position first, and needs.
pub(crate) struct Row {
    /// The mark's name in the args.
    pub name: &'static str,
    /// The fields the mark takes, its own position first.
    pub takes: &'static [Field],
    /// The fields the mark cannot do without.
    pub requires: &'static [Field],
}

impl Mark {
    /// Returns the mark's row of the table, the one place that says which fields a mark has.
    pub(crate) fn row(self) -> Row {
        use Field::{Colour, Dash, Hue, Linewidth, Opacity, Series, Tip, X, X2, Y, Y2};
        let (name, takes, requires): (_, &[Field], &[Field]) = match self {
            Mark::Line => (
                "line",
                &[
                    X, Y, Hue, Series, Tip, Colour, Opacity, Linewidth, Dash,
                ],
                &[X, Y],
            ),
            Mark::Dots => (
                "dots",
                &[
                    X, Y, Hue, Tip, Colour, Opacity,
                ],
                &[X, Y],
            ),
            Mark::Rect => (
                "rect",
                &[
                    X, X2, Y, Y2, Hue, Tip, Colour, Opacity,
                ],
                &[],
            ),
            Mark::RuleX => (
                "rule_x",
                &[
                    X, Y, Y2, Colour, Linewidth, Dash,
                ],
                &[X],
            ),
            Mark::RuleY => (
                "rule_y",
                &[
                    Y, X, X2, Colour, Linewidth, Dash,
                ],
                &[Y],
            ),
            Mark::Cells => ("cells", &[X, Y, Hue, Tip], &[X, Y, Hue]),
        };
        Row {
            name,
            takes,
            requires,
        }
    }
}

impl Field {
    /// Returns the field's name in the args.
    pub(crate) fn name(self) -> &'static str {
        match self {
            Field::X => "x",
            Field::X2 => "x2",
            Field::Y => "y",
            Field::Y2 => "y2",
            Field::Hue => "hue",
            Field::Series => "series",
            Field::Tip => "tip",
            Field::Colour => "colour",
            Field::Opacity => "opacity",
            Field::Linewidth => "linewidth",
            Field::Dash => "dash",
        }
    }
}

impl Layer {
    /// Returns every field besides the mark and whether it is given; a new field breaks this.
    pub(crate) fn given(&self) -> [(Field, bool); 11] {
        let Layer {
            mark: _,
            x,
            x2,
            y,
            y2,
            hue,
            series,
            tip,
            colour,
            opacity,
            linewidth,
            dash,
        } = self;
        [
            (Field::X, x.is_some()),
            (Field::X2, x2.is_some()),
            (Field::Y, y.is_some()),
            (Field::Y2, y2.is_some()),
            (Field::Hue, hue.is_some()),
            (Field::Series, series.is_some()),
            (Field::Tip, !tip.is_empty()),
            (Field::Colour, colour.is_some()),
            (Field::Opacity, opacity.is_some()),
            (Field::Linewidth, linewidth.is_some()),
            (Field::Dash, !dash.is_empty()),
        ]
    }

    /// Returns the positions the layer gives, by name, in the order of its mark's row.
    pub(crate) fn positions(&self) -> Vec<(&'static str, &Expr)> {
        self.mark
            .row()
            .takes
            .iter()
            .filter_map(|field| {
                let expr = match field {
                    Field::X => self.x.as_ref(),
                    Field::X2 => self.x2.as_ref(),
                    Field::Y => self.y.as_ref(),
                    Field::Y2 => self.y2.as_ref(),
                    _ => None,
                }?;
                Some((field.name(), expr))
            })
            .collect()
    }
}
