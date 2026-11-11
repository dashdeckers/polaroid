//! Loading a found plugin: Polars loads its library, and the kernels are those it describes.

use polaroid_plugin::{Kind, Library};
use polaroid_utils::Utils;

use crate::{Result, Scratch, UTILS};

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
