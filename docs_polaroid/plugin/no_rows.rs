//! A kernel library whose `describe` returns no rows, not even an empty text; the tests load it.

#![expect(
    unsafe_code,
    clippy::missing_safety_doc,
    reason = "Polars calls these symbols through raw pointers"
)]

use polaroid_plugin::{ArrowSchema, CallerContext, Kernel, Kind, SeriesExport, call, field};
use polars::prelude::{DataType, Field, PlSmallStr, PolarsResult, Series};
use schemars::JsonSchema;
use serde::Deserialize;

/// The kernel `describe` of this library, which returns a text column of no rows.
#[derive(Deserialize, JsonSchema)]
struct Describe {}

impl Kernel for Describe {
    const NAME: &'static str = "describe";
    const KIND: Kind = Kind::ReturnsScalar;
    const INPUTS: &'static [&'static str] = &[];

    fn field(
        &self,
        _: &[Field],
    ) -> PolarsResult<Field> {
        Ok(Field::new(PlSmallStr::EMPTY, DataType::String))
    }

    fn call(
        &self,
        _: &[Series],
    ) -> PolarsResult<Series> {
        Ok(Series::new_empty(PlSmallStr::EMPTY, &DataType::String))
    }
}

/// Runs `describe`; Polars must pass the pointers of a plugin's call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn _polars_plugin_describe(
    inputs: *mut SeriesExport,
    len: usize,
    kwargs: *const u8,
    kwargs_len: usize,
    out: *mut SeriesExport,
    _context: *const CallerContext,
) {
    unsafe { call::<Describe>(inputs, len, kwargs, kwargs_len, out) }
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
    unsafe { field::<Describe>(fields, len, out, kwargs, kwargs_len) }
}
