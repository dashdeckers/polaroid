//! The boundary Polars calls, and the one place `unsafe` is allowed: raw pointers in and out.

#![expect(
    unsafe_code,
    clippy::missing_safety_doc,
    reason = "Polars calls these symbols through raw pointers"
)]

use std::cell::RefCell;
use std::ffi::{CString, c_char};
use std::ptr::slice_from_raw_parts;

use polars::prelude::{CompatLevel, Field, PlSmallStr, PolarsResult};
use polars_arrow::ffi::{ArrowSchema, export_field_to_c, import_field_from_c};
use polars_ffi::version_0::{SeriesExport, export_series, import_series_buffer};

use crate::caught::caught;
use crate::kernel::Kernel;
use crate::kwargs::decoded;
use crate::promised::promised;

thread_local! {
    /// The message of the last call on this thread that failed, which Polars reads right after it.
    static LAST_ERROR: RefCell<CString> = RefCell::default();
}

/// The plugin ABI this boundary implements, 0.1: the field's symbol takes kwargs after `out`.
pub const VERSION: (u16, u16) = (0, 1);

/// Returns `VERSION` as Polars reads it: the major in the high 16 bits, the minor in the low.
#[unsafe(no_mangle)]
pub extern "C" fn _polars_plugin_get_version() -> u32 {
    let (major, minor) = VERSION;
    (u32::from(major) << 16) | u32::from(minor)
}

/// Returns the message of the last failed call on this thread, valid until the next one fails.
#[unsafe(no_mangle)]
pub extern "C" fn _polars_plugin_get_last_error_message() -> *const c_char {
    LAST_ERROR.with_borrow(|message| message.as_ptr())
}

/// Runs `K` on Polars' inputs; the pointers must be those Polars passes to `_polars_plugin_<NAME>`.
pub unsafe fn call<K: Kernel>(
    inputs: *mut SeriesExport,
    len: usize,
    kwargs: *const u8,
    kwargs_len: usize,
    out: *mut SeriesExport,
) {
    let kwargs = unsafe { slice(kwargs, kwargs_len) };
    let result = caught::<K, _>(|| {
        let inputs = unsafe { import_series_buffer(inputs, len) }?;
        let column = promised(&decoded::<K>(kwargs)?, &inputs)?;
        Ok(export_series(&column))
    });
    if let Some(column) = kept(result) {
        unsafe { out.write(column) }
    }
}

/// Returns `K`'s output field; the pointers must be those Polars passes to the field's symbol.
pub unsafe fn field<K: Kernel>(
    fields: *const ArrowSchema,
    len: usize,
    out: *mut ArrowSchema,
    kwargs: *const u8,
    kwargs_len: usize,
) {
    let (fields, kwargs) = unsafe { (slice(fields, len), slice(kwargs, kwargs_len)) };
    let result = caught::<K, _>(|| {
        let dtypes = fields
            .iter()
            .map(|field| Ok(Field::from(&unsafe { import_field_from_c(field) }?).dtype))
            .collect::<PolarsResult<Vec<_>>>()?;
        // Polars names the output after its first input, whatever name the field has
        let field = Field::new(PlSmallStr::EMPTY, decoded::<K>(kwargs)?.dtype(&dtypes)?);
        Ok(export_field_to_c(&field.to_arrow(CompatLevel::newest())))
    });
    if let Some(field) = kept(result) {
        unsafe { out.write(field) }
    }
}

/// Returns the `len` values at `data`, none if null; they must be initialised and aligned for `'a`.
unsafe fn slice<'a, T>(
    data: *const T,
    len: usize,
) -> &'a [T] {
    unsafe { slice_from_raw_parts(data, len).as_ref() }.unwrap_or_default()
}

/// Returns a result's value, or keeps its message for Polars to read and returns none.
fn kept<T>(result: Result<T, String>) -> Option<T> {
    result
        .inspect_err(|message| {
            LAST_ERROR.set(CString::new(message.replace('\0', " ")).unwrap_or_default())
        })
        .ok()
}
