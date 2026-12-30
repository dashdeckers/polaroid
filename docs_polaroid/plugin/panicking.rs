//! A kernel library of one kernel that panics, as a kernel with a bug would; the tests load it.

#![expect(
    unsafe_code,
    clippy::missing_safety_doc,
    reason = "Polars calls these symbols through raw pointers"
)]

use polaroid_plugin::{ArrowSchema, CallerContext, Kernel, Kind, SeriesExport, call, field};
use polars::prelude::{DataType, Field, PlSmallStr, PolarsResult, Series};
use schemars::JsonSchema;
use serde::Deserialize;

/// A kernel that needs no kwargs and panics when it runs, or already at plan time if asked to.
#[derive(Deserialize, JsonSchema)]
struct Panicking {
    /// If true, the kernel panics when Polars asks for its field.
    #[serde(default)]
    at_plan_time: bool,
}

impl Kernel for Panicking {
    const NAME: &'static str = "panicking";
    const KIND: Kind = Kind::Elementwise;
    const INPUTS: &'static [&'static str] = &["column"];

    fn field(
        &self,
        _: &[Field],
    ) -> PolarsResult<Field> {
        assert!(!self.at_plan_time, "a bug at plan time");
        Ok(Field::new(PlSmallStr::EMPTY, DataType::Float64))
    }

    fn call(
        &self,
        _: &[Series],
    ) -> PolarsResult<Series> {
        panic!("a bug at run time")
    }
}

/// Runs `panicking`; Polars must pass the pointers of a plugin's call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn _polars_plugin_panicking(
    inputs: *mut SeriesExport,
    len: usize,
    kwargs: *const u8,
    kwargs_len: usize,
    out: *mut SeriesExport,
    _context: *const CallerContext,
) {
    unsafe { call::<Panicking>(inputs, len, kwargs, kwargs_len, out) }
}

/// Returns the field of `panicking`; Polars must pass the pointers of a plugin's field.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn _polars_plugin_field_panicking(
    fields: *const ArrowSchema,
    len: usize,
    out: *mut ArrowSchema,
    kwargs: *const u8,
    kwargs_len: usize,
) {
    unsafe { field::<Panicking>(fields, len, out, kwargs, kwargs_len) }
}
