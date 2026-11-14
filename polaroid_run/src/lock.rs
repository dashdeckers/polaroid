//! The locked files of the output directory: `lock`, one run at a time, and the `log` of a run.

use std::fs::{self, File, OpenOptions, TryLockError};
use std::io::{self, ErrorKind};
use std::path::Path;

use polaroid_core::{Fault, POLAROID_DIRECTORY, Stage};

use crate::way::{create, way};

/// Opens or creates `.polaroid_run/<name>`, a plain file, and takes its lock while no run has it.
pub(crate) fn lock(
    directory: &Path,
    name: &str,
) -> Result<File, Fault> {
    let failed = |e| {
        Fault::new(
            Stage::Run,
            format!("cannot lock `{}`: {e}", directory.display()),
        )
    };
    let path = way(directory, &[POLAROID_DIRECTORY, name], None).map_err(failed)?;
    let file = match fs::symlink_metadata(&path) {
        Ok(found) if found.is_file() => OpenOptions::new()
            .write(true)
            .open(&path),
        Ok(_) => Err(io::Error::other(format!(
            "`{POLAROID_DIRECTORY}/{name}` is a link or a directory, where a file must be"
        ))),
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
