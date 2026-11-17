//! A kernel called from a pipeline file: `$kernel`, checked by the core with the table of `utils`.

mod calls;
mod groups;
mod refused;

use std::path::Path;

use polaroid_builtins::blocks;
use polaroid_core::registry::block;
use polaroid_core::{Block, Document, FrameId, Input, Kernels, Pipeline, Refusal, Registry, check};
use polaroid_library::{Plugin, kernels};
use polars::prelude::*;
use schemars::JsonSchema;
use serde::Deserialize;
use serde::de::DeserializeOwned;
use serde_json::{Value, json};

use crate::shared::queries::{ENGINES, collected, frame};
use crate::{Result, Scratch, UTILS};

/// Makes the frame of the kernels' tests, with its list columns `signal`, `index` and more.
#[derive(Deserialize, JsonSchema)]
struct Frame {}

impl Block<0, 1> for Frame {
    const INPUTS: [&'static str; 0] = [];
    const OUTPUTS: [&'static str; 1] = ["frame"];

    fn plan(
        &self,
        _: [Input; 0],
    ) -> std::result::Result<[LazyFrame; 1], Refusal> {
        let rows = frame().map_err(|error| Refusal::of(error.to_string()))?;
        Ok([rows.lazy()])
    }
}

/// Returns the kernel table with `utils` found and loaded, beside the directory it was found in.
fn utils() -> Result<(Scratch, Kernels)> {
    let scratch = Scratch::new()?;
    scratch.install("first/plugins/utils", UTILS)?;
    let found = scratch.find();
    let loads: Vec<_> = found
        .plugins
        .iter()
        .map(Plugin::load)
        .collect();
    Ok((scratch, kernels(&found, &loads)))
}

/// Returns the pipeline of `fields` as a file, checked with the built-ins, `frame` and `table`.
fn checked(
    table: &Kernels,
    mut fields: Value,
) -> Result<Pipeline> {
    fields["polars"] = json!(polars::VERSION);
    fields["outputs"] = json!([]);
    let document: Document = serde_json::from_value(fields)?;
    let registry = Registry::new(
        blocks()
            .into_iter()
            .chain([block::<Frame, _, _>("frame")]),
    );
    Ok(check(&document, &registry, table, Path::new("")))
}

/// Returns a node `id` of `block` that reads the frame of `from`, with `args`.
fn node(
    id: &str,
    block: &str,
    from: &str,
    args: Value,
) -> Value {
    json!({ "id": id, "block": block, "inputs": [format!("{from}/frame")], "args": args })
}

/// Returns a call of the kernel `utils.<name>` on the columns `inputs` with `kwargs`.
fn call(
    name: &str,
    inputs: &[&str],
    kwargs: Value,
) -> Value {
    let inputs: Vec<Value> = inputs
        .iter()
        .map(|input| json!({ "Column": input }))
        .collect();
    json!({ "$kernel": format!("utils.{name}"), "inputs": inputs, "kwargs": kwargs })
}

/// Returns `kwargs` read as the kernel `K`.
fn read<K: DeserializeOwned>(kwargs: &Value) -> Result<K> {
    Ok(serde_json::from_value(kwargs.clone())?)
}

/// Checks that the frame `frame` of `pipeline`, sorted by `key`, is `expected` in both engines.
fn gives(
    pipeline: &Pipeline,
    frame: &str,
    expected: LazyFrame,
) -> Result {
    let faults: Vec<String> = pipeline
        .faults()
        .map(ToString::to_string)
        .collect();
    assert_eq!(faults, Vec::<String>::new());
    let frame = FrameId::try_from(frame.to_owned())?;
    let plan = pipeline
        .plans(&[frame])
        .pop()
        .ok_or("a plan is asked")??;
    let sorted = |plan: LazyFrame| plan.sort(["key"], SortMultipleOptions::default());
    for engine in ENGINES {
        let got = collected(sorted(plan.clone()), engine)?;
        let want = collected(sorted(expected.clone()), engine)?;
        assert!(got.equals_missing(&want), "{got} in {engine:?}");
    }
    Ok(())
}
