//! A registry of the tests' blocks.

use polaroid_core::Registry;
use polaroid_core::registry::{block, sink, write, write_files};

use super::{Counts, Echo, Filter, Join, Panics, Rows, SaveCsv, Scan, Split, WriteCsv, WriteEach};

/// Returns a registry of the tests' blocks, with `Panics` in each of the three ways to write.
pub fn registry() -> Registry {
    Registry::new([
        block::<Rows, _, _>("rows"),
        block::<Scan, _, _>("scan"),
        block::<Echo, _, _>("echo"),
        block::<Filter, _, _>("filter"),
        block::<Join, _, _>("join"),
        block::<Split, _, _>("split"),
        block::<Counts, _, _>("counts"),
        sink::<SaveCsv, _>("save_csv"),
        write::<WriteCsv, _>("write_csv"),
        write_files::<WriteEach, _>("write_each"),
        sink::<Panics, _>("panics_in_sink"),
        write::<Panics, _>("panics"),
        write_files::<Panics, _>("panics_in_files"),
    ])
}
