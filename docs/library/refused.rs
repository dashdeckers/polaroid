//! Refusals, each with its reason, while the plugins beside them are still found and load.

use std::env::consts::DLL_EXTENSION;
use std::fs;

use polaroid_library::Refused;

use crate::shared::queries::built;
use crate::{ANOTHER_POLARS, PANICKING, Result, Scratch, TEXT, UTILS, library, refused};

#[test]
fn a_plugin_directory_without_a_library_is_refused() -> Result {
    let scratch = Scratch::new()?;
    scratch.write("first/plugins/empty/README", "no library")?;
    let reason = format!("has no library: a plugin directory has one `.{DLL_EXTENSION}` file");
    refused_when_found(&scratch, "first/plugins/empty", &reason)
}

#[test]
fn a_plugin_directory_with_two_libraries_is_refused_naming_both() -> Result {
    let scratch = Scratch::new()?;
    let (one, two) = (library("one"), library("two"));
    scratch.write(&format!("first/plugins/two/{one}"), "one")?;
    scratch.write(&format!("first/plugins/two/{two}"), "two")?;
    let reason = format!("has more than one library: `{one}`, `{two}`");
    refused_when_found(&scratch, "first/plugins/two", &reason)
}

#[test]
fn a_text_file_named_like_a_library_is_refused_by_its_export_table() -> Result {
    let scratch = Scratch::new()?;
    scratch.write(&format!("first/plugins/text/{}", library("text")), TEXT)?;
    let reason = format!("`{}` is not a library: Unknown file magic", library("text"));
    refused_when_found(&scratch, "first/plugins/text", &reason)
}

#[test]
fn a_polars_plugin_that_does_not_describe_itself_is_refused_by_its_export_table() -> Result {
    let scratch = Scratch::new()?;
    scratch.install("first/plugins/panicking", PANICKING)?;
    let file = library("panicking");
    let reason =
        format!("`{file}` does not describe itself: it does not export `_polars_plugin_describe`");
    refused_when_found(&scratch, "first/plugins/panicking", &reason)
}

#[test]
fn a_library_directly_in_a_plugins_directory_is_refused_and_another_file_passed_over() -> Result {
    let scratch = Scratch::new()?;
    scratch.install("first/plugins", UTILS)?;
    scratch.write("first/plugins/README", "plugins live in directories")?;
    let loose = format!("first/plugins/{}", library("polaroid_utils"));
    let reason =
        "is not in a plugin directory: a library goes in a directory named after its plugin";
    refused_when_found(&scratch, &loose, reason)
}

#[test]
fn a_directory_whose_name_is_not_a_plugin_name_is_refused_before_its_library_is_read() -> Result {
    let scratch = Scratch::new()?;
    scratch.write(&format!("first/plugins/My-Utils/{}", library("text")), TEXT)?;
    let reason = "`My-Utils` is not a plugin name: it has lower-case letters, digits and `_`, and \
        starts with a letter";
    refused_when_found(&scratch, "first/plugins/My-Utils", reason)
}

#[test]
fn a_plugins_directory_that_is_a_file_is_refused() -> Result {
    let scratch = Scratch::new()?;
    scratch.write("second/plugins", "a file")?;
    refused_when_found(
        &scratch,
        "second/plugins",
        "cannot be read: Not a directory (os error 20)",
    )
}

#[test]
fn a_directory_whose_name_differs_from_the_described_name_is_refused_when_loaded() -> Result {
    let scratch = Scratch::new()?;
    scratch.install("first/plugins/copy", UTILS)?;
    let reason = "is named `copy`, but its library describes the plugin `utils`";
    refused_when_loaded(&scratch, "first/plugins/copy", reason)
}

#[test]
fn a_library_built_with_another_polars_is_refused_when_loaded_naming_both_versions() -> Result {
    let scratch = Scratch::new()?;
    scratch.install("first/plugins/another_polars", ANOTHER_POLARS)?;
    let used = polars::VERSION;
    let reason = format!("was built with Polars 0.54.0, and polaroid uses Polars {used}");
    refused_when_loaded(&scratch, "first/plugins/another_polars", &reason)
}

#[test]
fn a_library_that_describes_a_kernel_it_does_not_export_is_refused_when_loaded() -> Result {
    let scratch = Scratch::new()?;
    let renamed = without("_polars_plugin_zip_binary")?;
    scratch.write(
        &format!("first/plugins/utils/{}", library("polaroid_utils")),
        renamed,
    )?;
    let found = scratch.find();
    let plugin = found
        .plugins
        .first()
        .ok_or("utils is found")?;
    let reason =
        "describes the kernel `zip_binary` and does not export `_polars_plugin_zip_binary`";
    assert_eq!(
        plugin.load().err(),
        Some(refused(scratch.path("first/plugins/utils"), reason))
    );
    Ok(())
}

/// Returns the bytes of the library of `utils` with `symbol` renamed, so that it is not exported.
fn without(symbol: &str) -> Result<Vec<u8>> {
    let symbol = format!("{symbol}\0").into_bytes();
    let mut bytes = fs::read(built("deps", "polaroid_utils")?)?;
    let starts = bytes
        .windows(symbol.len())
        .enumerate()
        .filter(|(_, window)| *window == symbol.as_slice())
        .map(|(start, _)| start)
        .collect::<Vec<_>>();
    for start in starts {
        if let Some(byte) = bytes.get_mut(start) {
            *byte = b'X';
        }
    }
    Ok(bytes)
}

/// Checks that finding refuses `relative` alone, for `reason`, and that `utils` still loads.
fn refused_when_found(
    scratch: &Scratch,
    relative: &str,
    reason: &str,
) -> Result {
    let expected = vec![refused(
        scratch.path(relative),
        reason,
    )];
    assert_eq!(refusals(scratch)?, (expected, Vec::new()));
    Ok(())
}

/// Checks that loading refuses `relative` alone, for `reason`, and that `utils` still loads.
fn refused_when_loaded(
    scratch: &Scratch,
    relative: &str,
    reason: &str,
) -> Result {
    let expected = vec![refused(
        scratch.path(relative),
        reason,
    )];
    assert_eq!(refusals(scratch)?, (Vec::new(), expected));
    Ok(())
}

/// Returns the refusals of finding and of loading, beside a `utils` that is found and loads.
fn refusals(scratch: &Scratch) -> Result<(Vec<Refused>, Vec<Refused>)> {
    scratch.install("first/plugins/utils", UTILS)?;
    let found = scratch.find();
    let mut loaded = Vec::new();
    let mut refused = Vec::new();
    for plugin in &found.plugins {
        match plugin.load() {
            Ok(plugin) => loaded.push(
                plugin
                    .name()
                    .to_string(),
            ),
            Err(refusal) => refused.push(refusal),
        }
    }
    assert!(loaded.contains(&"utils".to_string()), "{loaded:?}");
    Ok((found.refused, refused))
}
