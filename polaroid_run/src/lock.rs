//! The lock of the output folder, which one run at a time takes.

use std::fs::{self, File, TryLockError};
use std::io::{self, ErrorKind};
use std::path::Path;

use polaroid_core::{Fault, POLAROID_FOLDER, Stage};

use crate::way::{create, way};

/// Opens `.polaroid/lock`, a plain file, or creates it new, and takes its lock while no run has it.
pub(crate) fn lock(folder: &Path) -> Result<File, Fault> {
    let failed = |e| {
        Fault::new(
            Stage::Run,
            format!("cannot lock `{}`: {e}", folder.display()),
        )
    };
    let path = way(folder, &[POLAROID_FOLDER, "lock"], None).map_err(failed)?;
    let file = match fs::symlink_metadata(&path) {
        Ok(found) if found.is_file() => File::open(&path),
        Ok(_) => Err(io::Error::other(
            "`.polaroid/lock` is a link or a folder, where a file must be",
        )),
        Err(e) if e.kind() == ErrorKind::NotFound => create(&path),
        Err(e) => Err(e),
    }
    .map_err(failed)?;
    match file.try_lock() {
        Ok(()) => Ok(file),
        Err(TryLockError::WouldBlock) => {
            let why = format!("another run is writing into `{}`", folder.display());
            Err(Fault::new(Stage::Run, why))
        }
        Err(TryLockError::Error(e)) => Err(failed(e)),
    }
}
