//! A kernel's work run so that its error or its panic becomes a message the host can read.

use std::any::Any;
use std::panic::{AssertUnwindSafe, catch_unwind};

use polars::prelude::PolarsResult;

use crate::kernel::Kernel;

/// Returns what `work` returns, or the text of its error, or of its panic with the kernel's name.
pub(crate) fn caught<K: Kernel, T>(work: impl FnOnce() -> PolarsResult<T>) -> Result<T, String> {
    match catch_unwind(AssertUnwindSafe(work)) {
        Ok(result) => result.map_err(|error| error.to_string()),
        Err(panic) => Err(format!("{} panicked: {}", K::NAME, text(panic.as_ref()))),
    }
}

/// Returns the text a panic was raised with, or nothing if it was raised with something else.
fn text(panic: &(dyn Any + Send)) -> &str {
    panic
        .downcast_ref::<&str>()
        .copied()
        .or_else(|| {
            panic
                .downcast_ref::<String>()
                .map(String::as_str)
        })
        .unwrap_or_default()
}
