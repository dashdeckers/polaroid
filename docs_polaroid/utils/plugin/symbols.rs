//! The plugin symbols of the library: those of every library, and two per kernel it describes.

use std::collections::BTreeSet;
use std::fs;

use object::{File, Object};
use polaroid_plugin::{Library, VERSION};
use polaroid_utils::Utils;

use super::library;
use crate::Result;

#[test]
fn the_plugin_symbols_are_those_of_every_library_and_two_per_kernel_it_describes() -> Result {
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
    let mut expected = BTreeSet::from([
        "_polars_plugin_get_version".to_string(),
        "_polars_plugin_get_last_error_message".to_string(),
        "_polars_plugin_describe".to_string(),
        "_polars_plugin_field_describe".to_string(),
    ]);
    for kernel in Utils::kernels() {
        expected.insert(format!("_polars_plugin_{}", kernel.name));
        expected.insert(format!("_polars_plugin_field_{}", kernel.name));
    }
    assert_eq!(exported, expected);
    Ok(())
}

#[test]
fn the_library_reports_abi_0_1_which_is_the_version_of_this_polars() {
    assert_eq!(VERSION, (0, 1));
    assert_eq!(VERSION, polars_ffi::get_version());
}
