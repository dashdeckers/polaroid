//! A library describes itself through Polars: its name, its Polars version, and its kernels.

use std::path::PathBuf;

use polaroid_plugin::{Description, Kind};
use polaroid_utils::Utils;
use polars::prelude::*;

use super::{built, called, library};
use crate::Result;

/// Returns the description the library at `path` returns through Polars, as a host asks for it.
fn described(path: PathBuf) -> Result<Description> {
    let call = called(path, "describe", Kind::ReturnsScalar, Vec::new(), &[lit(0)])?;
    let rows = DataFrame::empty()
        .lazy()
        .select([call.alias("description")])
        .collect()?;
    let texts = rows
        .column("description")?
        .str()?
        .iter()
        .collect::<Vec<_>>();
    match texts.as_slice() {
        [Some(text)] => Ok(serde_json::from_str(text)?),
        _ => Err("the library returned no description of one text".into()),
    }
}

#[test]
fn the_library_describes_itself_as_utils_with_this_polars_and_seven_kernels() -> Result {
    let description = described(library()?)?;
    assert_eq!(description.name, "utils");
    assert_eq!(description.polars, polars::VERSION);
    assert!(description.unwinds);
    let kernels = description
        .kernels
        .iter()
        .map(|kernel| (kernel.name.as_str(), kernel.kind))
        .collect::<Vec<_>>();
    let expected = vec![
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
fn a_kernel_names_its_inputs_in_their_order() -> Result {
    let description = described(library()?)?;
    let inputs = description
        .kernels
        .iter()
        .map(|kernel| {
            kernel
                .inputs
                .join(" ")
        })
        .collect::<Vec<_>>();
    let expected = [
        "list_column",
        "value_column index_column",
        "signal_column",
        "signal_column",
        "x_column y_column xp_column",
        "value_column gate_column",
        "left_column right_column",
    ];
    assert_eq!(inputs, expected);
    Ok(())
}

#[test]
fn the_description_through_polars_is_the_one_the_library_makes_in_process() -> Result {
    assert_eq!(described(library()?)?, Description::of::<Utils>());
    Ok(())
}

#[test]
fn a_library_built_with_another_polars_describes_that_version() -> Result {
    let description = described(built("examples", "another_polars")?)?;
    assert_eq!(description.name, "another_polars");
    assert_eq!(description.polars, "0.54.0");
    assert!(
        description
            .kernels
            .is_empty()
    );
    Ok(())
}
