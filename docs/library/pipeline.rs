//! A kernel called from a pipeline file: `$kernel`, checked by the core with the table of `utils`.

mod refused;

use polaroid_builtins::blocks;
use polaroid_core::registry::block;
use polaroid_core::{Block, Document, FrameId, Input, Kernels, Pipeline, Refusal, Registry, check};
use polaroid_library::{Plugin, kernels};
use polaroid_utils::{AggLists, ApplyFft, ZipBinary};
use polars::prelude::*;
use schemars::JsonSchema;
use serde::Deserialize;
use serde::de::DeserializeOwned;
use serde_json::{Value, json};

use crate::shared::queries::{ENGINES, collected, expr, frame};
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
    Ok(check(&document, &registry, table))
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

#[test]
fn agg_lists_in_a_group_by_of_a_pipeline_file_gives_what_its_direct_call_gives() -> Result {
    let (_scratch, table) = utils()?;
    let kwargs =
        json!({ "list_length": 16, "aggregation": "mean", "empty": "null", "strict": true });
    let means = json!({ "Alias": [call("agg_lists", &["signal"], kwargs.clone()), "means"] });
    let pipeline = checked(
        &table,
        json!({ "nodes": [
        { "id": "rows", "block": "frame" },
        node("g", "group_by", "rows", json!({ "by": [{ "Column": "key" }], "aggs": [means] })),
    ] }),
    )?;
    let direct = expr(read::<AggLists>(&kwargs)?, &[col("signal")]).alias("means");
    let expected = frame()?
        .lazy()
        .group_by([col("key")])
        .agg([direct]);
    gives(&pipeline, "g/frame", expected)
}

#[test]
fn an_elementwise_kernel_in_with_columns_gives_what_its_direct_call_gives_even_nested() -> Result {
    let (_scratch, table) = utils()?;
    let lt = json!({ "op": "lt" });
    let add = json!({ "op": "add" });
    let below = json!({ "Alias": [call("zip_binary", &["signal", "index"], lt.clone()), "below"] });
    let inner = call("zip_binary", &["signal", "index"], add.clone());
    let nested = json!({ "$kernel": "utils.zip_binary", "inputs": [inner, { "Column": "index" }],
        "kwargs": lt });
    let nested = json!({ "Alias": [nested, "nested"] });
    let pipeline = checked(
        &table,
        json!({ "nodes": [
        { "id": "rows", "block": "frame" },
        node("w", "with_columns", "rows", json!({ "exprs": [below, nested] })),
    ] }),
    )?;
    let zip =
        |op: &Value, inputs: &[Expr]| read::<ZipBinary>(op).map(|kernel| expr(kernel, inputs));
    let sum = zip(&add, &[col("signal"), col("index")])?;
    let expected = frame()?
        .lazy()
        .with_columns([
            zip(&json!({ "op": "lt" }), &[col("signal"), col("index")])?.alias("below"),
            zip(&json!({ "op": "lt" }), &[sum, col("index")])?.alias("nested"),
        ]);
    gives(&pipeline, "w/frame", expected)
}

#[test]
fn kwargs_and_inputs_may_come_from_a_value_a_named_expression_a_function_and_a_group() -> Result {
    let (_scratch, table) = utils()?;
    let fft = json!({ "$kernel": "utils.apply_fft", "inputs": [{ "$arg": "x" }], "kwargs": {
        "sample_rate": { "$arg": "rate" }, "window": { "$value": "window" }, "scaling": "amplitude",
    } });
    let spectrum = json!({ "Alias": [{ "$expr": "fft", "with": { "x": { "$arg": "x" },
        "rate": { "$arg": "rate" } } }, "spectrum"] });
    let pipeline = checked(
        &table,
        json!({
            "nodes": [
                { "id": "rows", "block": "frame" },
                { "id": "u", "block": "spectra", "inputs": ["rows/frame"],
                    "with": { "x": { "Column": "signal" }, "rate": 100.0 } },
            ],
            "values": { "window": "hann" },
            "expressions": { "fft": fft },
            "groups": { "spectra": { "nodes": [
                { "id": "in", "block": "input" },
                node("w", "with_columns", "in", json!({ "exprs": [spectrum] })),
                node("out", "output", "w", json!({})),
            ] } },
        }),
    )?;
    let kwargs = json!({ "sample_rate": 100.0, "window": "hann", "scaling": "amplitude" });
    let direct = expr(read::<ApplyFft>(&kwargs)?, &[col("signal")]).alias("spectrum");
    gives(
        &pipeline,
        "u/out",
        frame()?
            .lazy()
            .with_columns([direct]),
    )
}
