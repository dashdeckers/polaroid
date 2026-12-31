//! A kernel library of one kernel whose result is not of the type its field says; tests load it.

#![expect(
    unsafe_code,
    clippy::missing_safety_doc,
    reason = "Polars calls these symbols through raw pointers"
)]

use polaroid_plugin::{
    ArrowSchema,
    CallerContext,
    Describe,
    Kernel,
    KernelDescription,
    Kind,
    Library,
    SeriesExport,
    call,
    field,
};
use polars::prelude::{DataType, PolarsResult, Series, polars_err};
use schemars::JsonSchema;
use serde::Deserialize;

/// The kernel library `lying`, which describes its one kernel.
struct Lying;

impl Library for Lying {
    const NAME: &'static str = "lying";

    fn kernels() -> Vec<KernelDescription> {
        vec![KernelDescription::of::<Halves>()]
    }
}

/// Halves a column and says the result keeps the input's type, which is a lie for integers.
#[derive(Deserialize, JsonSchema)]
struct Halves {}

impl Kernel for Halves {
    const NAME: &'static str = "halves";
    const KIND: Kind = Kind::Elementwise;
    const INPUTS: &'static [&'static str] = &["column"];

    fn dtype(
        &self,
        inputs: &[DataType],
    ) -> PolarsResult<DataType> {
        inputs
            .first()
            .cloned()
            .ok_or_else(|| polars_err!(ComputeError: "halves: one input"))
    }

    fn call(
        &self,
        inputs: &[Series],
        _: &DataType,
    ) -> PolarsResult<Series> {
        let input = inputs
            .first()
            .ok_or_else(|| polars_err!(ComputeError: "halves: one input"))?;
        Ok(input.cast(&DataType::Float64)? / 2.0)
    }
}

/// Returns the description of this library; Polars must pass the pointers of a plugin's call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn _polars_plugin_describe(
    inputs: *mut SeriesExport,
    len: usize,
    kwargs: *const u8,
    kwargs_len: usize,
    out: *mut SeriesExport,
    _context: *const CallerContext,
) {
    unsafe { call::<Describe<Lying>>(inputs, len, kwargs, kwargs_len, out) }
}

/// Returns the field of `describe`; Polars must pass the pointers of a plugin's field.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn _polars_plugin_field_describe(
    fields: *const ArrowSchema,
    len: usize,
    out: *mut ArrowSchema,
    kwargs: *const u8,
    kwargs_len: usize,
) {
    unsafe { field::<Describe<Lying>>(fields, len, out, kwargs, kwargs_len) }
}

/// Runs `halves`; Polars must pass the pointers of a plugin's call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn _polars_plugin_halves(
    inputs: *mut SeriesExport,
    len: usize,
    kwargs: *const u8,
    kwargs_len: usize,
    out: *mut SeriesExport,
    _context: *const CallerContext,
) {
    unsafe { call::<Halves>(inputs, len, kwargs, kwargs_len, out) }
}

/// Returns the field of `halves`; Polars must pass the pointers of a plugin's field.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn _polars_plugin_field_halves(
    fields: *const ArrowSchema,
    len: usize,
    out: *mut ArrowSchema,
    kwargs: *const u8,
    kwargs_len: usize,
) {
    unsafe { field::<Halves>(fields, len, out, kwargs, kwargs_len) }
}
