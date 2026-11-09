//! A writer's target in one run, refused before anything is made if its way is wrong.

use std::io;
use std::path::{Path, PathBuf};

use polaroid_core::{Fault, NodeId, Stage, Writing};

use crate::way::{names, way};

/// A writer's target: the writer, the target as written, and its names.
pub(super) struct Target {
    pub(super) writer: NodeId,
    pub(super) written: PathBuf,
    pub(super) names: Vec<String>,
}

impl Target {
    /// Returns the target of `writing` if its names and its way in `directory` are sound.
    pub(super) fn new(
        writing: &Writing,
        directory: &Path,
    ) -> Result<Target, Fault> {
        let mut target = Target {
            writer: writing
                .frame
                .node
                .clone(),
            written: writing
                .target
                .to_path_buf(),
            names: Vec::new(),
        };
        target.names = names(writing.target)
            .and_then(|names| way(directory, &names, None).map(|_| names))
            .map_err(|e| target.cannot(e))?;
        Ok(target)
    }

    /// Makes the fault of the writer for an error of the file system at its target.
    pub(super) fn cannot(
        &self,
        error: io::Error,
    ) -> Fault {
        let why = format!(
            "cannot write `{}`: {error}",
            self.written
                .display()
        );
        Fault {
            node: Some(self.writer.clone()),
            ..Fault::new(Stage::Run, why)
        }
    }
}
