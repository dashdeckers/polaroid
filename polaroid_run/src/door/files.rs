//! The folder a run hands a block that writes many files, which creates each file new by name.

use std::fs::File;
use std::path::{Path, PathBuf};

use polaroid_core::{Folder, Refusal};

use crate::way::{create, names, way};

/// A block's own folder, made new by the door through `way`.
pub(super) struct Files(pub(super) PathBuf);

impl Folder for Files {
    /// Creates the file `name` new inside the folder, making the folders on its way.
    fn create(
        &self,
        name: &Path,
    ) -> Result<File, Refusal> {
        names(name)
            .and_then(|names| way(&self.0, &names, Some(&mut Vec::new())))
            .and_then(|path| create(&path))
            .map_err(|e| Refusal::of(format!("cannot create `{}`: {e}", name.display())))
    }
}
