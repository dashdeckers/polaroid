//! A pipeline file opened: its plugins loaded, the file loaded, checked from its own directory.

use std::path::Path;

use polaroid_core::{Document, Fault, Kernels, Pipeline, Registry, State, check};
use polaroid_trust::User;

use crate::plugins::Plugins;
use crate::print::{self, Status};

/// Loads the pipeline file `file` and checks it with `registry` and `kernels`, from its directory.
pub fn opened(
    file: &Path,
    registry: &Registry,
    kernels: &Kernels,
) -> Result<Pipeline, Fault> {
    let document = Document::load(file)?;
    let directory = file
        .parent()
        .unwrap_or(Path::new(""));
    Ok(check(&document, registry, kernels, directory))
}

/// Returns the pipeline of `file` if it has no fault, else prints each fault and returns 1.
pub fn sound(
    file: &Path,
    registry: &Registry,
    kernels: &Kernels,
) -> Result<Pipeline, Status> {
    let faults: Vec<String> = match opened(file, registry, kernels) {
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

/// Returns the user directory, or says there is none and returns 3.
pub fn user(user: &Result<User, String>) -> Result<&User, Status> {
    user.as_ref()
        .map_err(|why| {
            print::err(why);
            Status::Failed
        })
}

/// Returns the plugins of `file` that may load, `allow` among them, or says why not and its status.
pub fn plugins(
    file: Option<&Path>,
    allow: &[String],
    found: &Result<User, String>,
) -> Result<Plugins, Status> {
    Plugins::loaded(user(found)?, file, allow).map_err(|wrong| {
        print::err(&wrong);
        Status::Wrong
    })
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
