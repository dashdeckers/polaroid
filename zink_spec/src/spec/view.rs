//! The part of a figure that is drawn, which a program sets that lets a person zoom a picture.

use schemars::JsonSchema;
use serde::Deserialize;

/// The part of the axes of numbers that is drawn: along an axis of the whole figure its start is
/// 0 and its end 1, so `[0.25, 0.75]` draws the middle half.
#[derive(Clone, Copy, Default, PartialEq, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct View {
    /// The part of every horizontal axis; all of it if left out.
    #[serde(default)]
    pub x: Option<[f64; 2]>,
    /// The part of every vertical axis; all of it if left out.
    #[serde(default)]
    pub y: Option<[f64; 2]>,
}
