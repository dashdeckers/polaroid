//! A kernel read from its kwargs, the pickle py-polars sends; empty kwargs are an empty dict.

use polars::prelude::{PolarsResult, polars_err};
use serde_pickle::{DeOptions, Deserializer};

use crate::kernel::Kernel;

/// The pickle of an empty dict, read when a caller sends no kwargs at all, as py-polars does.
const EMPTY_DICT: &[u8] = b"}.";

/// Returns the kernel its kwargs describe, or an error that names the kernel and the field.
pub(crate) fn decoded<K: Kernel>(kwargs: &[u8]) -> PolarsResult<K> {
    let pickle = if kwargs.is_empty() {
        EMPTY_DICT
    } else {
        kwargs
    };
    serde_path_to_error::deserialize(&mut Deserializer::new(pickle, DeOptions::new()))
        .map_err(|error| polars_err!(ComputeError: "{}: kwargs refused: {error}", K::NAME))
}
