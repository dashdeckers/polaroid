//! A block that records how many rows its input has at each call of `plan`.

use std::collections::BTreeMap;
use std::sync::Mutex;

use polaroid_core::{Block, Input, Refusal};
use polars::prelude::*;
use schemars::JsonSchema;
use serde::Deserialize;

/// The rows of the input at each call of `plan`, by the name of the node's `Counts`.
static CALLS: Mutex<BTreeMap<String, Vec<usize>>> = Mutex::new(BTreeMap::new());

/// Hands its frame on twice, and records the rows of its input at each call of `plan`.
#[derive(Deserialize, JsonSchema)]
pub struct Counts {
    pub name: String,
    /// Refuses or panics from the second call of `plan` on, as `refuse` or `panic` says.
    #[serde(default)]
    pub then: String,
}

impl Block<1, 2> for Counts {
    const INPUTS: [&'static str; 1] = ["frame"];
    const OUTPUTS: [&'static str; 2] = ["left", "right"];

    fn plan(
        &self,
        [input]: [Input; 1],
    ) -> Result<[LazyFrame; 2], Refusal> {
        let rows = input
            .frame
            .clone()
            .collect()?
            .height();
        let calls = record(&self.name, rows);
        match (calls, self.then.as_str()) {
            (2.., "refuse") => Err(Refusal::of("refused at the second call")),
            (2.., "panic") => panic!("panicked at the second call"),
            _ => Ok([
                input.frame.clone(),
                input.frame,
            ]),
        }
    }
}

/// Returns the rows that the input of the `Counts` called `name` had at each call of `plan`.
pub fn calls(name: &str) -> Vec<usize> {
    CALLS
        .lock()
        .map(|calls| {
            calls
                .get(name)
                .cloned()
                .unwrap_or_default()
        })
        .unwrap_or_default()
}

/// Records `rows` for the `Counts` called `name`, and returns how many calls it has had.
fn record(
    name: &str,
    rows: usize,
) -> usize {
    let Ok(mut calls) = CALLS.lock() else {
        return 0;
    };
    let list = calls
        .entry(name.to_owned())
        .or_default();
    list.push(rows);
    list.len()
}
