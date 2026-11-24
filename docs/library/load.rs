//! Loading a found plugin: its kernels are those it describes, or it is refused with a reason.

use std::fs;

use polaroid_plugin::{Kind, Library};
use polaroid_utils::Utils;

use crate::refused::refused_when_loaded;
use crate::shared::queries::library_file;
use crate::{
    ABORTING,
    ANOTHER_POLARS,
    NO_ROWS,
    PANICKING,
    Result,
    Scratch,
    UTILS,
    patched,
    refused,
    without,
};

#[test]
fn a_found_plugin_loaded_has_the_seven_kernels_of_utils_with_their_kinds() -> Result {
    let scratch = Scratch::new()?;
    scratch.install("first/plugins/utils", UTILS)?;
    let utils = scratch.load("utils")?;
    assert_eq!(utils.name(), "utils");
    let kernels = utils
        .kernels()
        .iter()
        .map(|kernel| {
            (
                kernel
                    .description()
                    .name
                    .as_str(),
                kernel
                    .description()
                    .kind,
            )
        })
        .collect::<Vec<_>>();
    let expected = [
        ("agg_lists", Kind::ReturnsScalar),
        ("agg_slices", Kind::Elementwise),
        ("apply_butterworth", Kind::Elementwise),
        ("apply_fft", Kind::Elementwise),
        ("apply_interp", Kind::Elementwise),
        ("cum_agg_runs", Kind::Elementwise),
        ("zip_binary", Kind::Elementwise),
    ];
    assert_eq!(kernels, expected);
    Ok(())
}

#[test]
fn a_loaded_kernel_is_described_as_the_library_describes_it_in_process_schema_and_all() -> Result {
    let scratch = Scratch::new()?;
    scratch.install("first/plugins/utils", UTILS)?;
    let utils = scratch.load("utils")?;
    let described = utils
        .kernels()
        .iter()
        .map(|kernel| {
            kernel
                .description()
                .clone()
        })
        .collect::<Vec<_>>();
    assert_eq!(described, Utils::kernels());
    Ok(())
}

#[test]
fn a_kernel_is_addressed_by_its_plugin_and_its_name() -> Result {
    let scratch = Scratch::new()?;
    scratch.install("first/plugins/utils", UTILS)?;
    let utils = scratch.load("utils")?;
    let fft = utils
        .kernel("apply_fft")
        .ok_or("utils has apply_fft")?;
    assert_eq!(
        fft.description()
            .name,
        "apply_fft"
    );
    assert!(
        utils
            .kernel("describe")
            .is_none()
    );
    Ok(())
}

#[test]
fn a_directory_whose_name_differs_from_the_described_name_is_refused_when_loaded() -> Result {
    let scratch = Scratch::new()?;
    scratch.install("first/plugins/copy", UTILS)?;
    let reason = "is named `copy`, but its library describes the plugin `utils`";
    refused_when_loaded(&scratch, "first/plugins/copy", Some("copy"), reason)
}

#[test]
fn a_library_built_with_another_polars_is_refused_when_loaded_naming_both_versions() -> Result {
    let scratch = Scratch::new()?;
    scratch.install("first/plugins/another_polars", ANOTHER_POLARS)?;
    let used = polars::VERSION;
    let reason = format!("was built with Polars 0.54.0, and polaroid uses Polars {used}");
    refused_when_loaded(
        &scratch,
        "first/plugins/another_polars",
        Some("another_polars"),
        &reason,
    )
}

#[test]
fn a_library_built_to_abort_on_a_panic_is_refused_when_loaded_saying_what_to_change() -> Result {
    let scratch = Scratch::new()?;
    scratch.install("first/plugins/aborting", ABORTING)?;
    let reason = "was built to abort on a panic, which would end polaroid: build it with \
        `panic = \"unwind\"` in its Cargo profile";
    refused_when_loaded(&scratch, "first/plugins/aborting", Some("aborting"), reason)
}

#[test]
fn a_library_whose_description_has_no_rows_is_refused_when_loaded() -> Result {
    let scratch = Scratch::new()?;
    scratch.install("first/plugins/no_rows", NO_ROWS)?;
    refused_when_loaded(
        &scratch,
        "first/plugins/no_rows",
        Some("no_rows"),
        "does not describe itself in one text",
    )
}

#[test]
fn a_library_that_describes_a_kernel_it_does_not_export_is_refused_when_loaded() -> Result {
    let scratch = Scratch::new()?;
    let renamed = without("_polars_plugin_zip_binary")?;
    scratch.write(
        &format!("first/plugins/utils/{}", library_file("polaroid_utils")),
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
        Some(refused(
            scratch.path("first/plugins/utils"),
            reason,
            Some("utils")
        ))
    );
    Ok(())
}

#[cfg(target_os = "linux")]
#[test]
fn a_library_that_needs_a_missing_library_does_not_load_and_polars_does_not_say_which() -> Result {
    let reason = refusal(patched("libgcc_s.so.1\0", "libgcc_X.so.1\0")?)?;
    assert_eq!(
        reason,
        "does not load: error loading dynamic library: dlopen failed"
    );
    Ok(())
}

#[test]
fn a_library_whose_description_lacks_a_field_is_refused_as_built_with_another_polaroid_plugin()
-> Result {
    let reason = refusal(patched("unwinds", "unwound")?)?;
    let start = "has a description that does not read, as a library built with another \
                 `polaroid_plugin` has: build it again with this polaroid's (missing field \
                 `unwinds`";
    assert!(reason.starts_with(start), "{reason}");
    Ok(())
}

#[test]
fn a_library_that_describes_a_kernel_with_no_kernel_name_is_refused_when_loaded() -> Result {
    let reason = refusal(patched("apply_butterworth", "Apply_butterworth")?)?;
    let rule = "it has lower-case letters, digits and `_`, and starts with a letter";
    assert_eq!(
        reason,
        format!("describes the kernel `Apply_butterworth`, which is not a kernel name: {rule}")
    );
    Ok(())
}

#[test]
fn loading_reads_the_exports_again_so_a_library_replaced_after_finding_is_refused() -> Result {
    let scratch = Scratch::new()?;
    let library = scratch.install("first/plugins/utils", UTILS)?;
    let found = scratch.find();
    let plugin = found
        .plugins
        .first()
        .ok_or("utils is found")?;
    fs::rename(scratch.install("replacement", PANICKING)?, &library)?;
    let file = library_file("polaroid_utils");
    let reason =
        format!("`{file}` does not describe itself: it does not export `_polars_plugin_describe`");
    assert_eq!(
        plugin.load().err(),
        Some(refused(
            scratch.path("first/plugins/utils"),
            &reason,
            Some("utils")
        ))
    );
    Ok(())
}

/// Returns why the library `bytes`, found as the plugin `utils`, is refused when loaded.
fn refusal(bytes: Vec<u8>) -> Result<String> {
    let scratch = Scratch::new()?;
    scratch.write(
        &format!("first/plugins/utils/{}", library_file("polaroid_utils")),
        bytes,
    )?;
    let found = scratch.find();
    let plugin = found
        .plugins
        .first()
        .ok_or("utils is found")?;
    match plugin.load() {
        Ok(_) => Err("the library loads".into()),
        Err(refused) => Ok(refused.reason),
    }
}
