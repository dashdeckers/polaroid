//! A kernel library that describes itself as built with another Polars, 0.54.0; the tests load it.

#![expect(
    unsafe_code,
    clippy::missing_safety_doc,
    reason = "Polars calls these symbols through raw pointers"
)]

use polaroid_plugin::{ArrowSchema, CallerContext, Kernel, Kind, SeriesExport, call, field};
use polars::prelude::{DataType, Field, NamedFrom, PlSmallStr, PolarsResult, Series};
use schemars::JsonSchema;
use serde::Deserialize;

/// The description this library returns, as one built with Polars 0.54.0 would.
const DESCRIPTION: &str =
    r#"{"name":"another_polars","polars":"0.54.0","kernels":[],"unwinds":true}"#;

/// The kernel `describe` of this library, written by hand to name another Polars.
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
        Ok(Series::new(PlSmallStr::EMPTY, [DESCRIPTION]))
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
