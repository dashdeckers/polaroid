//! A pipeline file opened: loaded first, then checked from its own directory.

use std::path::Path;

use polaroid_core::{Document, Fault, Kernels, Pipeline, Registry, State, check};

use crate::print::{self, Status};

/// Returns the directory of the pipeline file `file`, the empty one for a bare name.
pub fn directory(file: &Path) -> &Path {
    file.parent()
        .unwrap_or(Path::new(""))
}

/// Loads the pipeline file `file`, or prints its fault and returns 1.
pub fn loaded(file: &Path) -> Result<Document, Status> {
    Document::load(file).map_err(|fault| {
        print::err(&fault.to_string());
        Status::Faults
    })
}

/// Checks `document` of the pipeline file `file` with `registry` and `kernels`, from its directory.
pub fn opened(
    document: &Document,
    file: &Path,
    registry: &Registry,
    kernels: &Kernels,
) -> Pipeline {
    check(document, registry, kernels, directory(file))
}

/// Returns `pipeline` if it has no fault, else prints each fault and returns 1.
pub fn sound(pipeline: Pipeline) -> Result<Pipeline, Status> {
    if pipeline
        .faults()
        .next()
        .is_none()
    {
        return Ok(pipeline);
    }
    for fault in pipeline.faults() {
        print::err(&fault.to_string());
    }
    Err(Status::Faults)
}

/// Returns the fault of each incomplete node, in order.
pub fn incomplete(pipeline: &Pipeline) -> Vec<&Fault> {
    pipeline
        .order()
        .iter()
        .filter_map(|id| {
            match &pipeline
                .node(id)?
                .state
            {
                State::Incomplete(fault) => Some(fault),
                _ => None,
            }
        })
        .collect()
}
