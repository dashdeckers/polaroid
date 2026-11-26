//! A layer: its mark, its fields, and the table of the fields each mark takes and requires.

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
    /// A colour for each value: of text with a legend, or a number along the ramp and a colour bar.
    #[serde(default)]
    pub hue: Option<Expr>,
    /// A line for each value, in one colour.
    #[serde(default)]
    pub series: Option<Expr>,
    /// The values each item shows under the cursor.
    #[serde(default)]
    pub tip: Vec<Expr>,
    /// The colour of the whole layer, as CSS writes it; refused beside a `hue`.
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
    /// The width of each dot in pixels; the theme's if left out.
    #[serde(default)]
    pub size: Option<f64>,
    /// A marker for each value, in the order of d3's symbols, the same in every figure.
    #[serde(default)]
    pub shape: Option<Expr>,
    /// The marker of every dot, a circle if left out; refused beside a `shape`.
    #[serde(default)]
    pub marker: Option<Marker>,
    /// `none` draws the outline of each dot alone, as matplotlib's `fillstyle`; `full` if left out.
    #[serde(default)]
    pub fillstyle: Option<Fillstyle>,
    /// Sets the marks of the values of a `hue` beside each other at each x, as seaborn's; bars of a
    /// hue are dodged unless this says `false`, which is refused, since stacking is not built.
    #[serde(default)]
    pub dodge: Option<bool>,
    /// A group for each name on x, labelled once under its run of names.
    #[serde(default)]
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

/// A field of a layer besides its mark, by which the table names it.
#[derive(Clone, Copy, PartialEq, Eq, IntoStaticStr)]
#[strum(serialize_all = "snake_case")]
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
    Size,
    Shape,
    Marker,
    Fillstyle,
    Dodge,
    XGroup,
}

/// A mark's row of the table: the fields it takes, its own position first, and those it requires.
pub(crate) struct Row {
    /// The fields the mark takes, its own position first.
    pub takes: &'static [Field],
    /// The fields the mark cannot do without.
    pub requires: &'static [Field],
}

impl Mark {
    /// Returns whether the mark's `x` may be names, each at a place of its own under its name.
    pub(crate) fn names(self) -> bool {
        matches!(self, Mark::Dots | Mark::RuleX | Mark::Bar | Mark::Cells)
    }

    /// Returns the mark's row of the table, the one place that says which fields a mark has.
    pub(crate) fn row(self) -> Row {
        use Field::{
            Colour,
            Dash,
            Dodge,
            Fillstyle,
            Hue,
            Linewidth,
            Marker,
            Opacity,
            Series,
            Shape,
            Size,
            Tip,
            X,
            X2,
            XGroup,
            Y,
            Y2,
        };
        let (takes, requires): (&[Field], &[Field]) = match self {
            Mark::Line => (
                &[
                    X, Y, Hue, Series, Tip, Colour, Opacity, Linewidth, Dash,
                ],
                &[X, Y],
            ),
            Mark::Dots => (
                &[
                    X, Y, Hue, Tip, Colour, Opacity, Size, Shape, Marker, Fillstyle, Dodge, XGroup,
                ],
                &[X, Y],
            ),
            Mark::Rect => (
                &[
                    X, X2, Y, Y2, Hue, Tip, Colour, Opacity,
                ],
                &[],
            ),
            Mark::RuleX => (
                &[
                    X, Y, Y2, Colour, Opacity, Linewidth, Dash,
                ],
                &[X],
            ),
            Mark::RuleY => (
                &[
                    Y, X, X2, Colour, Opacity, Linewidth, Dash,
                ],
                &[Y],
            ),
            Mark::Cells => (&[X, Y, Hue, Tip], &[X, Y, Hue]),
            Mark::Bar => (&[X, Y, Hue, Tip, Dodge, XGroup], &[X, Y]),
            Mark::Segment => (
                &[
                    X, Y, X2, Y2, Hue, Tip, Colour, Opacity, Linewidth, Dash,
                ],
                &[X, Y, X2, Y2],
            ),
        };
        Row { takes, requires }
    }
}

impl Layer {
    /// Returns every field besides the mark and whether it is given; a new field breaks this.
    pub(crate) fn given(&self) -> [(Field, bool); 17] {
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
            size,
            shape,
            marker,
            fillstyle,
            dodge,
            x_group,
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
            (Field::Size, size.is_some()),
            (Field::Shape, shape.is_some()),
            (Field::Marker, marker.is_some()),
            (Field::Fillstyle, fillstyle.is_some()),
            (Field::Dodge, dodge.is_some()),
            (Field::XGroup, x_group.is_some()),
        ]
    }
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
