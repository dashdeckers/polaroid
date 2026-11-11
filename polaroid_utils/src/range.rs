//! Ranges of an index, each bound closed or open, that select the values paired with it.

use schemars::JsonSchema;
use serde::Deserialize;

/// A bound of a range: closed takes in the value at the bound, open leaves it out.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum Bound {
    Closed,
    Open,
}

/// A range from `lower` to `upper`, each a value and its bound; read from `[lo, hi]` it is closed.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize, JsonSchema)]
#[serde(from = "Written")]
pub struct Range {
    pub lower: (f64, Bound),
    pub upper: (f64, Bound),
}

/// A range as kwargs write it: both bounds given, or two values that are closed.
#[derive(Deserialize, JsonSchema)]
#[serde(untagged)]
enum Written {
    Bounded(((f64, Bound), (f64, Bound))),
    Closed((f64, f64)),
}

impl From<Written> for Range {
    fn from(written: Written) -> Self {
        match written {
            Written::Bounded((lower, upper)) => Self { lower, upper },
            Written::Closed((lo, hi)) => Self {
                lower: (lo, Bound::Closed),
                upper: (hi, Bound::Closed),
            },
        }
    }
}

impl Range {
    /// Returns true if `value` lies in the range; NaN lies in none, and neither does a NaN bound.
    pub fn contains(
        &self,
        value: f64,
    ) -> bool {
        let above = match self.lower {
            (lo, Bound::Closed) => value >= lo,
            (lo, Bound::Open) => value > lo,
        };
        let below = match self.upper {
            (hi, Bound::Closed) => value <= hi,
            (hi, Bound::Open) => value < hi,
        };
        above && below
    }
}
