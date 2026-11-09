//! The lock of the output directory, which one run at a time takes.

use std::fs::{self, File, TryLockError};
use std::io::{self, ErrorKind};
use std::path::Path;

use polaroid_core::{Fault, POLAROID_DIRECTORY, Stage};

use crate::way::{create, way};

/// Opens `.polaroid/lock`, a plain file, or creates it new, and takes its lock while no run has it.
pub(crate) fn lock(directory: &Path) -> Result<File, Fault> {
    let failed = |e| {
        Fault::new(
            Stage::Run,
            format!("cannot lock `{}`: {e}", directory.display()),
        )
    };
    let path = way(directory, &[POLAROID_DIRECTORY, "lock"], None).map_err(failed)?;
    let file = match fs::symlink_metadata(&path) {
        Ok(found) if found.is_file() => File::open(&path),
        Ok(_) => Err(io::Error::other(
            "`.polaroid/lock` is a link or a directory, where a file must be",
        )),
        Err(e) if e.kind() == ErrorKind::NotFound => create(&path),
        Err(e) => Err(e),
    }
    .map_err(failed)?;
    match file.try_lock() {
        Ok(()) => Ok(file),
        Err(TryLockError::WouldBlock) => {
            let why = format!("another run is writing into `{}`", directory.display());
            Err(Fault::new(Stage::Run, why))
        }
        Err(TryLockError::Error(e)) => Err(failed(e)),
    }
}
