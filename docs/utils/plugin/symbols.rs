//! The plugin symbols of the library, and the version of the plugin ABI it reports.

use std::collections::BTreeSet;
use std::fs;

use object::{File, Object};
use polaroid_plugin::{Kernel, VERSION};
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
fn the_plugin_symbols_of_the_library_are_the_version_the_last_error_and_two_per_kernel() -> Result {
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

#[test]
fn the_library_reports_abi_0_1_which_is_the_version_of_this_polars() {
    assert_eq!(VERSION, (0, 1));
    assert_eq!(VERSION, polars_ffi::get_version());
}
