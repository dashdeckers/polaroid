//! A pipeline file opened: loaded, then checked with the registry from the file's own directory.

use std::path::Path;

use polaroid_core::{Document, Fault, Kernels, Pipeline, Registry, check};

/// Loads the pipeline file `file` and checks it with `registry`, from the file's directory.
pub fn opened(
    file: &Path,
    registry: &Registry,
) -> Result<Pipeline, Fault> {
    let document = Document::load(file)?;
    let directory = file
        .parent()
        .unwrap_or(Path::new(""));
    Ok(check(&document, registry, &Kernels::default(), directory))
}
