//! The symbols of the library: the version, the last error, and two for each kernel.

use std::collections::BTreeSet;
use std::fs;

use object::{File, Object};
use polaroid_plugin::Kernel;
use polaroid_utils::{
    AggLists,
    AggSlices,
    ApplyButterworth,
    ApplyFft,
    ApplyInterp,
    CumAggRuns,
    ZipBinary,
};

use super::library;
use crate::Result;

#[test]
fn the_library_exports_the_version_the_last_error_and_two_symbols_per_kernel_only() -> Result {
    let bytes = fs::read(library()?)?;
    let exported = File::parse(bytes.as_slice())?
        .exports()?
        .iter()
        .filter_map(|export| {
            String::from_utf8(
                export
                    .name()
                    .to_vec(),
            )
            .ok()
        })
        .filter(|name| name.starts_with("_polars_plugin_"))
        .collect::<BTreeSet<_>>();
    let kernels = [
        AggLists::NAME,
        AggSlices::NAME,
        ApplyButterworth::NAME,
        ApplyFft::NAME,
        ApplyInterp::NAME,
        CumAggRuns::NAME,
        ZipBinary::NAME,
    ];
    let mut expected = BTreeSet::from([
        "_polars_plugin_get_version".to_string(),
        "_polars_plugin_get_last_error_message".to_string(),
    ]);
    for name in kernels {
        expected.insert(format!("_polars_plugin_{name}"));
        expected.insert(format!("_polars_plugin_field_{name}"));
    }
    assert_eq!(exported, expected);
    Ok(())
}
