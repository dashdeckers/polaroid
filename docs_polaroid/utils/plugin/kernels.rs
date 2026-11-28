//! Every kernel through the library: what its `field` plans and its `call` gives, in both engines.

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

use super::{frame, plugin};
use crate::{ENGINES, Result, collected, kernel};

/// Checks that `K` plans and gives through the library what it does directly on the same columns.
fn agrees<K: Kernel>(
    kwargs: Value,
    inputs: &[&str],
) -> Result {
    let rows = frame()?;
    let mut fields = Vec::new();
    let mut columns = Vec::new();
    for name in inputs {
        let column = rows.column(name)?;
        fields.push(
            column
                .field()
                .into_owned(),
        );
        columns.push(
            column
                .as_materialized_series()
                .clone(),
        );
    }
    let direct = kernel::<K>(kwargs.clone())?;
    let (planned, given) = (direct.field(&fields)?, direct.call(&columns)?);
    let exprs = inputs
        .iter()
        .map(|name| col(*name))
        .collect::<Vec<_>>();
    let plan = rows
        .lazy()
        .select([plugin::<K>(&kwargs, &exprs)?.alias("out")]);
    let schema = plan
        .clone()
        .collect_schema()?;
    assert_eq!(schema.get("out"), Some(planned.dtype()), "{}", K::NAME);
    for engine in ENGINES {
        let out = collected(plan.clone(), engine)?;
        let out = out
            .column("out")?
            .as_materialized_series();
        assert_eq!(out.dtype(), given.dtype(), "{} in {engine:?}", K::NAME);
        assert!(out.equals_missing(&given), "{} in {engine:?}", K::NAME);
    }
    Ok(())
}

#[test]
fn every_kernel_plans_and_gives_through_the_library_what_it_does_directly() -> Result {
    let lists =
        json!({ "list_length": 16, "aggregation": "max", "empty": "null", "strict": false });
    let slices = json!({
        "aggregation": "mean",
        "slices_include": [[2.0, 9.0]],
        "slices_exclude": [[4.0, 5.0]],
        "empty": "null"
    });
    let lowpass = json!({ "sample_rate": 100.0, "max_freq": 20.0, "filter_order": 2 });
    let fft = json!({ "sample_rate": 100.0, "window": "hann", "scaling": "amplitude" });
    let runs = json!({ "aggregation": "sum", "outside": "zero" });
    agrees::<AggLists>(lists, &["signal"])?;
    agrees::<AggSlices>(slices, &["signal", "index"])?;
    agrees::<ApplyButterworth>(lowpass, &["signal"])?;
    agrees::<ApplyFft>(fft, &["signal"])?;
    agrees::<ApplyInterp>(json!({ "strict": true }), &["x", "signal", "xp"])?;
    agrees::<CumAggRuns>(runs, &["signal", "gate"])?;
    agrees::<ZipBinary>(json!({ "op": "sub" }), &["signal", "index"])?;
    agrees::<ZipBinary>(json!({ "op": "lt" }), &["signal", "index"])
}
