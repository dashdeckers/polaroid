//! A call of a loaded kernel: it returns what the kernel returns when called directly.

use polaroid_library::Loaded;
use polaroid_plugin::Kernel;
use polaroid_utils::{AggLists, ApplyFft, ZipBinary};
use polars::prelude::*;
use serde_json::{Value, json};

use crate::shared::queries::{ENGINES, collected, expr, frame};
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
    let direct = serde_json::from_value::<K>(kwargs.clone())?.call(&columns)?;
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
fn a_kernel_of_a_loaded_plugin_gives_what_the_kernel_gives_directly_in_both_engines() -> Result {
    let scratch = Scratch::new()?;
    scratch.install("first/plugins/utils", UTILS)?;
    let utils = scratch.load("utils")?;
    let fft = json!({ "sample_rate": 100.0, "window": "hann", "scaling": "amplitude" });
    agrees::<ApplyFft>(&utils, fft, &["signal"])?;
    agrees::<ZipBinary>(&utils, json!({ "op": "sub" }), &["signal", "index"])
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
