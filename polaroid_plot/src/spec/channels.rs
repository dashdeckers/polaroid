//! The channels and the look of each mark, read alike whatever the mark.

use polars::prelude::Expr;

use super::marks::{Cells, Dots, Layer, Line, Rect, RuleX, RuleY};

impl Layer {
    /// Returns the channels that place the marks, by their names in the layer.
    pub fn positions(&self) -> Vec<(&'static str, &Expr)> {
        match self {
            Layer::Line(Line { x, y, .. })
            | Layer::Dots(Dots { x, y, .. })
            | Layer::Cells(Cells { x, y, .. }) => {
                vec![("x", x), ("y", y)]
            }
            Layer::Rect(rect) => vec![
                ("x", &rect.x),
                ("x2", &rect.x2),
                ("y", &rect.y),
                ("y2", &rect.y2),
            ],
            Layer::RuleX(rule) => vec![("x", &rule.x)],
            Layer::RuleY(rule) => vec![("y", &rule.y)],
        }
    }

    /// Returns the channel `hue`, if the layer has one.
    pub fn hue(&self) -> Option<&Expr> {
        match self {
            Layer::Line(line) => line.hue.as_ref(),
            Layer::Dots(dots) => dots.hue.as_ref(),
            Layer::Rect(rect) => rect.hue.as_ref(),
            Layer::Cells(cells) => Some(&cells.hue),
            Layer::RuleX(_) | Layer::RuleY(_) => None,
        }
    }

    /// Returns the channel `series` of a line, which splits it without colouring it.
    pub fn series(&self) -> Option<&Expr> {
        match self {
            Layer::Line(line) => line.series.as_ref(),
            _ => None,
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
    pub fn colour(&self) -> Option<&str> {
        match self {
            Layer::Line(Line { colour, .. })
            | Layer::Dots(Dots { colour, .. })
            | Layer::Rect(Rect { colour, .. })
            | Layer::RuleX(RuleX { colour, .. })
            | Layer::RuleY(RuleY { colour, .. }) => colour.as_deref(),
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
