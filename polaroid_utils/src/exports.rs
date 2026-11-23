//! The symbols Polars calls in this library: two for each kernel and two for `describe`.

#![expect(
    unsafe_code,
    reason = "Polars calls these symbols through raw pointers"
)]

use polaroid_plugin::{ArrowSchema, CallerContext, Describe, SeriesExport, call, field};

use crate::library::Utils;
use crate::{AggLists, AggSlices, ApplyButterworth, ApplyFft, ApplyInterp, CumAggRuns, ZipBinary};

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
    unsafe { call::<Describe<Utils>>(inputs, len, kwargs, kwargs_len, out) }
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
    unsafe { field::<Describe<Utils>>(fields, len, out, kwargs, kwargs_len) }
}

/// Runs `agg_lists`; Polars must pass the pointers of a plugin's call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn _polars_plugin_agg_lists(
    inputs: *mut SeriesExport,
    len: usize,
    kwargs: *const u8,
    kwargs_len: usize,
    out: *mut SeriesExport,
    _context: *const CallerContext,
) {
    unsafe { call::<AggLists>(inputs, len, kwargs, kwargs_len, out) }
}

/// Returns the field of `agg_lists`; Polars must pass the pointers of a plugin's field.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn _polars_plugin_field_agg_lists(
    fields: *const ArrowSchema,
    len: usize,
    out: *mut ArrowSchema,
    kwargs: *const u8,
    kwargs_len: usize,
) {
    unsafe { field::<AggLists>(fields, len, out, kwargs, kwargs_len) }
}

/// Runs `agg_slices`; Polars must pass the pointers of a plugin's call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn _polars_plugin_agg_slices(
    inputs: *mut SeriesExport,
    len: usize,
    kwargs: *const u8,
    kwargs_len: usize,
    out: *mut SeriesExport,
    _context: *const CallerContext,
) {
    unsafe { call::<AggSlices>(inputs, len, kwargs, kwargs_len, out) }
}

/// Returns the field of `agg_slices`; Polars must pass the pointers of a plugin's field.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn _polars_plugin_field_agg_slices(
    fields: *const ArrowSchema,
    len: usize,
    out: *mut ArrowSchema,
    kwargs: *const u8,
    kwargs_len: usize,
) {
    unsafe { field::<AggSlices>(fields, len, out, kwargs, kwargs_len) }
}

/// Runs `apply_butterworth`; Polars must pass the pointers of a plugin's call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn _polars_plugin_apply_butterworth(
    inputs: *mut SeriesExport,
    len: usize,
    kwargs: *const u8,
    kwargs_len: usize,
    out: *mut SeriesExport,
    _context: *const CallerContext,
) {
    unsafe { call::<ApplyButterworth>(inputs, len, kwargs, kwargs_len, out) }
}

/// Returns the field of `apply_butterworth`; Polars must pass the pointers of a plugin's field.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn _polars_plugin_field_apply_butterworth(
    fields: *const ArrowSchema,
    len: usize,
    out: *mut ArrowSchema,
    kwargs: *const u8,
    kwargs_len: usize,
) {
    unsafe { field::<ApplyButterworth>(fields, len, out, kwargs, kwargs_len) }
}

/// Runs `apply_fft`; Polars must pass the pointers of a plugin's call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn _polars_plugin_apply_fft(
    inputs: *mut SeriesExport,
    len: usize,
    kwargs: *const u8,
    kwargs_len: usize,
    out: *mut SeriesExport,
    _context: *const CallerContext,
) {
    unsafe { call::<ApplyFft>(inputs, len, kwargs, kwargs_len, out) }
}

/// Returns the field of `apply_fft`; Polars must pass the pointers of a plugin's field.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn _polars_plugin_field_apply_fft(
    fields: *const ArrowSchema,
    len: usize,
    out: *mut ArrowSchema,
    kwargs: *const u8,
    kwargs_len: usize,
) {
    unsafe { field::<ApplyFft>(fields, len, out, kwargs, kwargs_len) }
}

/// Runs `apply_interp`; Polars must pass the pointers of a plugin's call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn _polars_plugin_apply_interp(
    inputs: *mut SeriesExport,
    len: usize,
    kwargs: *const u8,
    kwargs_len: usize,
    out: *mut SeriesExport,
    _context: *const CallerContext,
) {
    unsafe { call::<ApplyInterp>(inputs, len, kwargs, kwargs_len, out) }
}

/// Returns the field of `apply_interp`; Polars must pass the pointers of a plugin's field.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn _polars_plugin_field_apply_interp(
    fields: *const ArrowSchema,
    len: usize,
    out: *mut ArrowSchema,
    kwargs: *const u8,
    kwargs_len: usize,
) {
    unsafe { field::<ApplyInterp>(fields, len, out, kwargs, kwargs_len) }
}

/// Runs `cum_agg_runs`; Polars must pass the pointers of a plugin's call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn _polars_plugin_cum_agg_runs(
    inputs: *mut SeriesExport,
    len: usize,
    kwargs: *const u8,
    kwargs_len: usize,
    out: *mut SeriesExport,
    _context: *const CallerContext,
) {
    unsafe { call::<CumAggRuns>(inputs, len, kwargs, kwargs_len, out) }
}

/// Returns the field of `cum_agg_runs`; Polars must pass the pointers of a plugin's field.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn _polars_plugin_field_cum_agg_runs(
    fields: *const ArrowSchema,
    len: usize,
    out: *mut ArrowSchema,
    kwargs: *const u8,
    kwargs_len: usize,
) {
    unsafe { field::<CumAggRuns>(fields, len, out, kwargs, kwargs_len) }
}

/// Runs `zip_binary`; Polars must pass the pointers of a plugin's call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn _polars_plugin_zip_binary(
    inputs: *mut SeriesExport,
    len: usize,
    kwargs: *const u8,
    kwargs_len: usize,
    out: *mut SeriesExport,
    _context: *const CallerContext,
) {
    unsafe { call::<ZipBinary>(inputs, len, kwargs, kwargs_len, out) }
}

/// Returns the field of `zip_binary`; Polars must pass the pointers of a plugin's field.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn _polars_plugin_field_zip_binary(
    fields: *const ArrowSchema,
    len: usize,
    out: *mut ArrowSchema,
    kwargs: *const u8,
    kwargs_len: usize,
) {
    unsafe { field::<ZipBinary>(fields, len, out, kwargs, kwargs_len) }
}
