//! Catching a panic in block code or in Polars, as a fault.

use std::panic::{AssertUnwindSafe, catch_unwind};

use crate::fault::{Fault, Stage};

/// Runs `call` and turns a panic into a fault at stage `Panic`.
pub fn caught<T>(call: impl FnOnce() -> T) -> Result<T, Fault> {
    catch_unwind(AssertUnwindSafe(call)).map_err(|panic| {
        let why = panic
            .downcast_ref::<&str>()
            .map(|text| text.to_string())
            .or_else(|| {
                panic
                    .downcast_ref::<String>()
                    .cloned()
            })
            .unwrap_or_else(|| "a panic with no message".to_owned());
        Fault::new(Stage::Panic, why)
    })
}
