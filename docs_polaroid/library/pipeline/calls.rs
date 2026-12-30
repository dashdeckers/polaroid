//! A kernel called from a pipeline file gives what its direct call gives, and the file stays as is.

use polaroid_core::Document;
use polaroid_utils::{AggLists, AggSlices, ApplyButterworth, ApplyFft, ZipBinary};
use polars::prelude::*;
use serde_json::{Value, json};

use super::{call, checked, gives, node, read, utils};
use crate::Result;
use crate::shared::queries::{expr, frame};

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

#[test]
fn null_is_taken_where_a_kernel_allows_it_and_gives_what_its_direct_call_gives() -> Result {
    let (_scratch, table) = utils()?;
    let filter = json!({ "sample_rate": 100, "min_freq": null, "max_freq": 20 });
    let slices = json!({ "aggregation": "sum", "slices_include": null, "empty": "zero" });
    let alias = |call: Value, name: &str| json!({ "Alias": [call, name] });
    let filtered = alias(
        call("apply_butterworth", &["signal"], filter.clone()),
        "filtered",
    );
    let sliced = alias(
        call("agg_slices", &["signal", "index"], slices.clone()),
        "sliced",
    );
    let pipeline = checked(
        &table,
        json!({ "nodes": [
            { "id": "rows", "block": "frame" },
            node("w", "with_columns", "rows", json!({ "exprs": [filtered, sliced] })),
        ] }),
    )?;
    let filtered = expr(read::<ApplyButterworth>(&filter)?, &[col("signal")]);
    let sliced = expr(read::<AggSlices>(&slices)?, &[col("signal"), col("index")]);
    let expected = frame()?
        .lazy()
        .with_columns([
            filtered.alias("filtered"),
            sliced.alias("sliced"),
        ]);
    gives(&pipeline, "w/frame", expected)
}

#[test]
fn the_table_lists_each_kernel_of_a_loaded_plugin_as_plugin_dot_kernel_with_what_it_takes() -> Result
{
    let (_scratch, table) = utils()?;
    let names: Vec<&str> = table
        .list()
        .map(|(name, _)| name)
        .collect();
    let expected = [
        "utils.agg_lists",
        "utils.agg_slices",
        "utils.apply_butterworth",
        "utils.apply_fft",
        "utils.apply_interp",
        "utils.cum_agg_runs",
        "utils.zip_binary",
    ];
    assert_eq!(names, expected);
    let lists = table
        .list()
        .find_map(|(name, takes)| (name == "utils.agg_lists").then_some(takes))
        .ok_or("utils lists agg_lists")??;
    assert_eq!(lists.inputs, ["list_column"]);
    assert_eq!(
        lists.kwargs["properties"]["aggregation"]["$ref"],
        "#/$defs/Aggregation"
    );
    assert_eq!(lists.kwargs["$defs"]["Aggregation"]["type"], "string");
    Ok(())
}

#[test]
fn a_pipeline_file_with_a_kernel_call_is_saved_as_written_with_no_path_bytes_or_flags() -> Result {
    let (scratch, table) = utils()?;
    let kwargs =
        json!({ "list_length": 16, "aggregation": "mean", "empty": "null", "strict": true });
    let file = json!({
        "polars": polars::VERSION,
        "nodes": [
            { "id": "rows", "block": "frame", "args": {} },
            node("g", "group_by", "rows", json!({ "by": [{ "Column": "key" }],
                "aggs": [call("agg_lists", &["signal"], kwargs)] })),
        ],
    });
    let (written, saved) = (scratch.path("written.json"), scratch.path("saved.json"));
    std::fs::write(&written, serde_json::to_string_pretty(&file)?)?;
    let document = Document::load(&written)?;
    let resolved = super::checked(&table, file.clone())?;
    let args = resolved
        .node(&"g".into())
        .and_then(|node| node.args.clone())
        .unwrap_or_default();
    assert!(
        args.to_string()
            .contains("FfiPlugin"),
        "the check reads Polars' own call"
    );
    document.save(&saved)?;
    let text = std::fs::read_to_string(&saved)?;
    assert_eq!(serde_json::from_str::<Value>(&text)?, file);
    for machine in [
        "FfiPlugin",
        "flags",
        "polaroid_utils",
        "check_lengths",
    ] {
        assert!(!text.contains(machine), "{machine}");
    }
    Ok(())
}
