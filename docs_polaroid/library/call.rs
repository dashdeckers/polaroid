//! A call of a loaded kernel: it returns what the kernel returns when called directly.

use polaroid_library::Loaded;
use polaroid_plugin::Kernel;
use polaroid_utils::{
    AggLists,
    AggSlices,
    ApplyButterworth,
    ApplyFft,
    ApplyInterp,
    CumAggRuns,
    ZipBinary,
};
use polars::prelude::*;
use serde_json::{Value, json};

use crate::shared::queries::{ENGINES, called, collected, expr, frame};
use crate::{Result, Scratch, UTILS};

/// Checks that the loaded kernel `K` returns on `inputs` what `K` returns when called directly.
fn agrees<K: Kernel>(
    utils: &Loaded,
    kwargs: Value,
    inputs: &[&str],
) -> Result {
    let rows = frame()?;
    let columns = inputs
        .iter()
        .map(|name| {
            Ok(rows
                .column(name)?
                .as_materialized_series()
                .clone())
        })
        .collect::<Result<Vec<_>>>()?;
    let direct = called(&serde_json::from_value::<K>(kwargs.clone())?, &columns)?;
    let exprs = inputs
        .iter()
        .map(|name| col(*name))
        .collect::<Vec<_>>();
    let kernel = utils
        .kernel(K::NAME)
        .ok_or("utils has the kernel")?;
    let plan = rows
        .lazy()
        .select([kernel
            .call(&exprs, &kwargs)?
            .alias("out")]);
    for engine in ENGINES {
        let out = collected(plan.clone(), engine)?;
        let out = out
            .column("out")?
            .as_materialized_series();
        assert!(out.equals_missing(&direct), "{} in {engine:?}", K::NAME);
    }
    Ok(())
}

#[test]
fn every_kernel_of_a_loaded_plugin_returns_what_the_kernel_returns_directly_in_both_engines()
-> Result {
    let scratch = Scratch::new()?;
    scratch.install("first/plugins/utils", UTILS)?;
    let utils = scratch.load("utils")?;
    let lists =
        json!({ "list_length": 16, "aggregation": "max", "empty": "null", "strict": false });
    let bounded = json!({
        "aggregation": "mean",
        "slices_include": [[2, 9], [[10.0, "open"], [12, "closed"]]],
        "slices_exclude": [[4.0, 5.0]],
        "empty": "zero"
    });
    let whole = json!({ "aggregation": "sum", "empty": "null" });
    let integers =
        json!({ "sample_rate": 100, "min_freq": null, "max_freq": 20, "filter_order": 2 });
    let fft = json!({ "sample_rate": 100.0, "window": "hann", "scaling": "amplitude" });
    let runs = json!({ "aggregation": "sum", "outside": "zero" });
    agrees::<AggLists>(&utils, lists, &["signal"])?;
    agrees::<AggSlices>(&utils, bounded, &["signal", "index"])?;
    agrees::<AggSlices>(&utils, whole, &["signal", "index"])?;
    agrees::<ApplyButterworth>(&utils, integers, &["signal"])?;
    agrees::<ApplyFft>(&utils, fft, &["signal"])?;
    agrees::<ApplyInterp>(&utils, json!({ "strict": true }), &["x", "signal", "xp"])?;
    agrees::<CumAggRuns>(&utils, runs, &["signal", "gate"])?;
    agrees::<ZipBinary>(&utils, json!({ "op": "lt" }), &["signal", "index"])
}

#[test]
fn agg_lists_of_a_loaded_plugin_is_an_aggregation_in_group_by_in_both_engines() -> Result {
    let scratch = Scratch::new()?;
    scratch.install("first/plugins/utils", UTILS)?;
    let utils = scratch.load("utils")?;
    let kwargs =
        json!({ "list_length": 16, "aggregation": "sum", "empty": "zero", "strict": false });
    let loaded = utils
        .kernel("agg_lists")
        .ok_or("utils has agg_lists")?
        .call(&[col("signal")], &kwargs)?;
    let direct = expr(
        serde_json::from_value::<AggLists>(kwargs)?,
        &[col("signal")],
    );
    let grouped = |call: Expr| {
        frame().map(|rows| {
            rows.lazy()
                .group_by([col("key")])
                .agg([call])
                .sort(["key"], SortMultipleOptions::default())
        })
    };
    for engine in ENGINES {
        let got = collected(grouped(loaded.clone())?, engine)?;
        let expected = collected(grouped(direct.clone())?, engine)?;
        assert!(got.equals_missing(&expected), "{got} in {engine:?}");
    }
    Ok(())
}

#[test]
fn the_expression_of_a_kernel_call_is_unchanged_when_written_as_json_and_read_back() -> Result {
    let scratch = Scratch::new()?;
    scratch.install("first/plugins/utils", UTILS)?;
    let utils = scratch.load("utils")?;
    let kwargs =
        json!({ "list_length": 4, "aggregation": "mean", "empty": "null", "strict": true });
    let made = utils
        .kernel(AggLists::NAME)
        .ok_or("utils has agg_lists")?
        .call(&[col("signal")], &kwargs)?;
    let read: Expr = serde_json::from_value(serde_json::to_value(&made)?)?;
    assert_eq!(read, made);
    Ok(())
}
