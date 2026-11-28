//! A panic in a kernel through a library: an error with the kernel's name, never a crash.

use polaroid_plugin::Kind;
use polars::prelude::*;
use serde_json::json;

use super::{built, called, frame, pickled};
use crate::{ENGINES, Result, collected, refusal};

/// Returns a call of the kernel `panicking` of the example library, which `kwargs` passes.
fn panicking(kwargs: Vec<u8>) -> Result<Expr> {
    let library = built("examples", "panicking")?;
    called(
        library,
        "panicking",
        Kind::Elementwise,
        kwargs,
        &[col("signal")],
    )
}

#[test]
fn a_panic_when_a_kernel_runs_is_an_error_that_names_the_kernel_in_both_engines() -> Result {
    let rows = frame()?
        .lazy()
        .select([panicking(Vec::new())?]);
    assert!(
        rows.clone()
            .collect_schema()
            .is_ok()
    );
    for engine in ENGINES {
        let why = collected(rows.clone(), engine)
            .err()
            .map(|error| error.to_string());
        let text = "the plugin failed with message: panicking panicked: a bug at run time";
        assert!(why.is_some_and(|why| why.contains(text)), "{engine:?}");
    }
    Ok(())
}

#[test]
fn a_panic_at_plan_time_is_an_error_that_names_the_kernel() -> Result {
    let kwargs = pickled(&json!({ "at_plan_time": true }))?;
    let schema = frame()?
        .lazy()
        .select([panicking(kwargs)?])
        .collect_schema();
    let text = "the plugin failed with message: panicking panicked: a bug at plan time";
    assert!(refusal(schema).is_some_and(|why| why.contains(text)));
    Ok(())
}
