//! The table of the fields each mark takes and requires, the one place that says them.

use polars::prelude::Expr;
use strum::{Display, IntoStaticStr};

use super::{Layer, Mark};

/// A field of a layer besides its mark, by which the table names it.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Display, IntoStaticStr)]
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

impl Field {
    /// Returns whether the field is a position: `x`, `x2`, `y` or `y2`.
    pub(crate) fn position(self) -> bool {
        matches!(self, Field::X | Field::X2 | Field::Y | Field::Y2)
    }

    /// Returns the field of the groups of this position's names: `x_group` for `x`.
    pub(crate) fn group(self) -> Option<Field> {
        (self == Field::X).then_some(Field::XGroup)
    }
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
    /// Returns each channel the layer gives, a column of the frame, in the order of its mark's row.
    pub(crate) fn channels(&self) -> Vec<(Field, &Expr)> {
        let given = [
            (Field::X, &self.x),
            (Field::X2, &self.x2),
            (Field::Y, &self.y),
            (Field::Y2, &self.y2),
            (Field::Hue, &self.hue),
            (Field::Series, &self.series),
            (Field::Shape, &self.shape),
            (Field::XGroup, &self.x_group),
        ];
        self.mark
            .row()
            .takes
            .iter()
            .filter_map(|field| {
                given
                    .iter()
                    .find(|(channel, _)| channel == field)
                    .and_then(|(channel, expr)| Some((*channel, expr.as_ref()?)))
            })
            .collect()
    }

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
