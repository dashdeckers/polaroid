//! A layer read from its args, and its channels and look, read alike whatever the mark.

use polars::prelude::Expr;
use serde::de::{DeserializeOwned, Error};
use serde::{Deserialize, Deserializer};
use serde_json::{Map, Value};

use super::marks::{Cells, Dots, Layer, Line, Rect, RuleX, RuleY};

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
            Mark::Line => read(fields).map(Self::Line),
            Mark::Dots => read(fields).map(Self::Dots),
            Mark::Rect => read(fields).map(Self::Rect),
            Mark::RuleX => read(fields).map(Self::RuleX),
            Mark::RuleY => read(fields).map(Self::RuleY),
            Mark::Cells => read(fields).map(Self::Cells),
        }
        .map_err(D::Error::custom)
    }
}

/// Reads `fields` as one mark's, an error inside a field naming that field.
fn read<T: DeserializeOwned>(fields: Value) -> Result<T, String> {
    serde_path_to_error::deserialize(fields).map_err(|wrong| {
        let path = wrong
            .path()
            .to_string();
        match path.as_str() {
            "." => wrong
                .into_inner()
                .to_string(),
            _ => format!("`{path}`: {}", wrong.inner()),
        }
    })
}

impl Layer {
    /// Returns the channels that place the marks, by their names in the layer.
    pub fn positions(&self) -> Vec<(&'static str, &Expr)> {
        match self {
            Layer::Line(Line { x, y, .. })
            | Layer::Dots(Dots { x, y, .. })
            | Layer::Cells(Cells { x, y, .. }) => {
                vec![("x", x), ("y", y)]
            }
            Layer::Rect(rect) => given([
                ("x", rect.x.as_ref()),
                ("x2", rect.x2.as_ref()),
                ("y", rect.y.as_ref()),
                ("y2", rect.y2.as_ref()),
            ]),
            Layer::RuleX(rule) => given([
                ("x", Some(&rule.x)),
                ("y", rule.y.as_ref()),
                ("y2", rule.y2.as_ref()),
            ]),
            Layer::RuleY(rule) => given([
                ("y", Some(&rule.y)),
                ("x", rule.x.as_ref()),
                ("x2", rule.x2.as_ref()),
            ]),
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

/// Returns the channels of `channels` that are given, in their order.
fn given<'e, const N: usize>(
    channels: [(&'static str, Option<&'e Expr>); N]
) -> Vec<(&'static str, &'e Expr)> {
    channels
        .into_iter()
        .filter_map(|(name, expr)| Some((name, expr?)))
        .collect()
}
