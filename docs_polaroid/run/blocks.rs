//! The runner's own test blocks, and a registry of them beside the core's.

mod writers;

use std::collections::BTreeMap;
use std::sync::Mutex;

use polaroid_core::registry::{block, sink, write, write_files};
use polaroid_core::{Block, Input, Refusal, Registry};
use polars::prelude::*;
use schemars::JsonSchema;
use serde::Deserialize;

use self::writers::{Makes, Noted, Reruns};
use crate::core_tests::blocks::{
    Echo,
    Filter,
    Join,
    Rows,
    SaveCsv,
    Scan,
    Split,
    WriteCsv,
    WriteEach,
};

/// The rows each `Tally` saw and each call of its `plan`, and each call of a `Noted`, by name.
static SEEN: Mutex<BTreeMap<String, Vec<usize>>> = Mutex::new(BTreeMap::new());

/// Hands its frame on and notes the rows of `n` as they pass, or panics then if `panics`.
#[derive(Deserialize, JsonSchema)]
pub struct Tally {
    pub name: String,
    #[serde(default)]
    pub panics: bool,
}

/// Hands its frame on with `n` turned into text, or halved if `halves`, while it tells Polars that
/// `n` keeps its type.
#[derive(Deserialize, JsonSchema)]
pub struct Lies {
    #[serde(default)]
    pub halves: bool,
}

impl Block for Tally {
    const INPUTS: [&'static str; 1] = ["frame"];
    const OUTPUTS: [&'static str; 1] = ["frame"];

    fn plan(
        &self,
        [input]: [Input; 1],
    ) -> Result<[LazyFrame; 1], Refusal> {
        note(&format!("{} plans", self.name), 0);
        let (name, panics) = (self.name.clone(), self.panics);
        let counted = move |n: Column| {
            if panics {
                panic!("tally broke");
            }
            note(&name, n.len());
            Ok(n)
        };
        let n = col("n").map(counted, |_, field| Ok(field.clone()));
        Ok([input
            .frame
            .with_column(n)])
    }
}

impl Block for Lies {
    const INPUTS: [&'static str; 1] = ["frame"];
    const OUTPUTS: [&'static str; 1] = ["frame"];

    fn plan(
        &self,
        [input]: [Input; 1],
    ) -> Result<[LazyFrame; 1], Refusal> {
        let halves = self.halves;
        let lie = move |n: Column| match halves {
            true => Ok((n
                .as_materialized_series()
                .cast(&DataType::Float64)?
                / 2.0)
                .into_column()),
            false => n.cast(&DataType::String),
        };
        let lied = col("n").map(lie, |_, field| Ok(field.clone()));
        Ok([input
            .frame
            .with_column(lied)])
    }
}

/// Notes `rows` under `name`.
fn note(
    name: &str,
    rows: usize,
) {
    if let Ok(mut seen) = SEEN.lock() {
        seen.entry(name.to_owned())
            .or_default()
            .push(rows);
    }
}

/// Returns the rows noted under `name`, one entry for each batch or call.
pub fn seen(name: &str) -> Vec<usize> {
    SEEN.lock()
        .map(|seen| {
            seen.get(name)
                .cloned()
                .unwrap_or_default()
        })
        .unwrap_or_default()
}

/// Returns a registry of the core's test blocks that the runner's tests use, and its own.
pub fn registry() -> Registry {
    Registry::new([
        block::<Rows, _, _>("rows"),
        block::<Scan, _, _>("scan"),
        block::<Echo, _, _>("echo"),
        block::<Filter, _, _>("filter"),
        block::<Split, _, _>("split"),
        block::<Join, _, _>("join"),
        block::<Tally, _, _>("tally"),
        block::<Lies, _, _>("lies"),
        sink::<SaveCsv, _>("save_csv"),
        write::<WriteCsv, _>("write_csv"),
        write::<Noted, _>("noted"),
        write::<Reruns, _>("reruns"),
        write_files::<WriteEach, _>("write_each"),
        write_files::<Makes, _>("makes"),
    ])
}
