//! A registry of the tests' blocks.

use polaroid_core::Registry;
use polaroid_core::registry::{block, sink, write};

use super::{Counts, Filter, Join, Panics, Rows, SaveCsv, Scan, Split, WriteCsv};

/// Returns a registry of the tests' blocks, with `Panics` as a sink and as a write.
pub fn registry() -> Registry {
    Registry::new([
        block::<Rows, _, _>("rows"),
        block::<Scan, _, _>("scan"),
        block::<Filter, _, _>("filter"),
        block::<Join, _, _>("join"),
        block::<Split, _, _>("split"),
        block::<Counts, _, _>("counts"),
        sink::<SaveCsv, _>("save_csv"),
        write::<WriteCsv, _>("write_csv"),
        sink::<Panics, _>("panics_in_sink"),
        write::<Panics, _>("panics"),
    ])
}
