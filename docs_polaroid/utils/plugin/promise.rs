//! A kernel keeps its promise: its result has the type its field says, checked at each call.

use polaroid_plugin::Kind;
use polaroid_utils::ZipBinary;
use polars::prelude::*;
use serde_json::json;

use super::{built, called, frame, plugin};
use crate::{ENGINES, Result, collected};

#[test]
fn a_kernel_that_tells_the_truth_passes_over_a_batch_of_no_rows() -> Result {
    let inputs = [col("signal"), col("index")];
    let call = plugin::<ZipBinary>(&json!({ "op": "sub" }), &inputs)?.alias("out");
    let plan = frame()?
        .clear()
        .lazy()
        .select([call]);
    let planned = plan
        .clone()
        .collect_schema()?;
    for engine in ENGINES {
        let rows = collected(plan.clone(), engine)?;
        assert_eq!(rows.schema(), &planned, "{engine:?}");
    }
    Ok(())
}

#[test]
fn a_kernel_whose_result_is_not_of_its_fields_type_fails_naming_both_types_also_over_no_rows()
-> Result {
    let halves = called(
        built("examples", "lying")?,
        "halves",
        Kind::Elementwise,
        Vec::new(),
        &[col("key")],
    )?;
    let why = "the plugin failed with message: halves returned f64 where its field says i64";
    for rows in [frame()?, frame()?.clear()] {
        for engine in ENGINES {
            let plan = rows
                .clone()
                .lazy()
                .select([halves.clone()]);
            let failed = collected(plan, engine)
                .err()
                .map(|error| error.to_string());
            assert!(failed.is_some_and(|text| text.contains(why)), "{engine:?}");
        }
    }
    Ok(())
}
