//! The note: a text in Typst for whoever reads the pipeline, with no inputs and no outputs.

use polaroid_core::{Block, Input, Refusal};
use polars::prelude::LazyFrame;
use schemars::JsonSchema;
use serde::Deserialize;

/// Carries a text in Typst for whoever reads the pipeline; it reads no frame and makes none.
#[derive(Deserialize, JsonSchema)]
pub struct Note {
    /// The text in Typst, which polaroid never compiles; empty if left out.
    #[serde(default)]
    #[schemars(extend("format" = "lines"))]
    pub typst: String,
    /// The width of the note in points, from 160 to 960; 400 if left out.
    #[serde(default = "four_hundred")]
    pub width: f64,
}

/// Returns 400, the width of a note in points when `width` is left out.
fn four_hundred() -> f64 {
    400.0
}

impl Block<0, 0> for Note {
    const INPUTS: [&'static str; 0] = [];
    const OUTPUTS: [&'static str; 0] = [];

    /// Refuses a width out of 160 to 960.
    fn valid(&self) -> Result<(), Refusal> {
        match (160.0..=960.0).contains(&self.width) {
            true => Ok(()),
            false => Err(Refusal::at(
                "/width",
                format!("a width is from 160 to 960, and {} is not", self.width),
            )),
        }
    }

    fn plan(
        &self,
        _: [Input; 0],
    ) -> Result<[LazyFrame; 0], Refusal> {
        Ok([])
    }
}
