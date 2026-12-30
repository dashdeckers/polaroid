//! Plots: the block `plot`, whose args are a plot spec and which adds a column of pictures.

use polaroid_core::registry::{Entry, block};
use polaroid_core::{Block, Input, Pointer, Refusal, first_paragraph};
use polars::prelude::LazyFrame;
use schemars::JsonSchema;
use serde::Deserialize;
use zink_spec::Error;

// the schema and its help are those of `zink_spec::Plot`; a doc comment here would wrap them
#[derive(Deserialize, JsonSchema)]
#[serde(transparent)]
struct Plot(zink_spec::Plot);

impl Block for Plot {
    const INPUTS: [&'static str; 1] = ["frame"];
    const OUTPUTS: [&'static str; 1] = ["frame"];

    /// Refuses, at its field, what of the args alone cannot be drawn.
    fn valid(&self) -> Result<(), Refusal> {
        zink_spec::valid(&self.0).map_err(refused)
    }

    /// Gathers the rows of each figure and adds the column `plot`, and `hover` where the spec
    /// asks for it; refused if the frame has either already.
    fn plan(
        &self,
        [input]: [Input; 1],
    ) -> Result<[LazyFrame; 1], Refusal> {
        let frame = zink_spec::plan(&self.0, input.frame, &input.columns).map_err(refused)?;
        Ok([frame])
    }
}

/// Returns the refusal of `error`, at its place and for its reason.
fn refused(error: Error) -> Refusal {
    Refusal {
        at: error
            .at
            .as_deref()
            .map(Pointer::from),
        ..Refusal::of(first_paragraph(&error.why))
    }
}

/// Returns the entry of the block `plot`, for `Registry::new` beside the built-ins.
pub fn blocks() -> Vec<Entry> {
    vec![block::<Plot, _, _>("plot")]
}
