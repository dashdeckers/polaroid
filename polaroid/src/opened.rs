//! A pipeline file opened: loaded, checked from the file's own directory, and refused if faulty.

use std::path::Path;

use polaroid_core::{Document, Fault, Kernels, Pipeline, Registry, check};

use crate::print::{self, Status};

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

/// Returns the pipeline of `file` if it has no fault, else prints each fault and returns 1.
pub fn sound(
    file: &Path,
    registry: &Registry,
) -> Result<Pipeline, Status> {
    let faults: Vec<String> = match opened(file, registry) {
        Ok(pipeline) => {
            let faults: Vec<String> = pipeline
                .faults()
                .map(ToString::to_string)
                .collect();
            if faults.is_empty() {
                return Ok(pipeline);
            }
            faults
        }
        Err(fault) => vec![fault.to_string()],
    };
    for fault in &faults {
        print::err(fault);
    }
    Err(Status::Faults)
}
