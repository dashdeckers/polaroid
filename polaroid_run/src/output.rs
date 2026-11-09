//! The output folder: the one folder polaroid writes in, refused, taken or handed over.

use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};
use std::{fs, path};

use polaroid_core::{Fault, POLAROID_FOLDER, Stage};

use crate::way::way;

/// The output folder by its real path, which polaroid owns.
#[derive(Clone, Debug)]
pub struct Output {
    folder: PathBuf,
}

impl Output {
    /// Opens `folder` for the pipeline file `pipeline` if it is polaroid's, empty or missing.
    pub fn open(
        folder: &Path,
        pipeline: &Path,
    ) -> Result<Output, Fault> {
        let output = allowed(folder, pipeline)?;
        let empty = match fs::read_dir(&output.folder) {
            Ok(mut found) => found
                .next()
                .is_none(),
            Err(e) if e.kind() == ErrorKind::NotFound => true,
            Err(e) => return Err(failed(&output.folder, e)),
        };
        if output.owned()? || empty {
            output.marked()
        } else {
            Err(refused(
                &output.folder,
                "has files and no `.polaroid`, so it is not polaroid's: \
                 a person must hand it over first",
            ))
        }
    }

    /// Hands `folder` over to polaroid as `open` would take it, whatever it has in it.
    pub fn hand_over(
        folder: &Path,
        pipeline: &Path,
    ) -> Result<Output, Fault> {
        allowed(folder, pipeline)?.marked()
    }

    /// Returns the real path of the folder.
    pub fn folder(&self) -> &Path {
        &self.folder
    }

    /// Checks whether the folder has `.polaroid`, and refuses one that is a link or a file.
    fn owned(&self) -> Result<bool, Fault> {
        let mark = self.mark()?;
        match fs::symlink_metadata(&mark) {
            Ok(found) if found.is_dir() => Ok(true),
            Ok(_) => Err(refused(
                &mark,
                "is a link or a file, where a folder must be",
            )),
            Err(e) if e.kind() == ErrorKind::NotFound => Ok(false),
            Err(e) => Err(failed(&mark, e)),
        }
    }

    /// Makes the folder if it is missing, and its `.polaroid` unless it has one.
    fn marked(self) -> Result<Output, Fault> {
        match fs::create_dir(&self.folder) {
            Err(e) if e.kind() == ErrorKind::NotFound => {
                let why = "cannot be made, as the folder above it does not exist";
                return Err(refused(&self.folder, why));
            }
            Err(e) if e.kind() != ErrorKind::AlreadyExists => {
                return Err(failed(&self.folder, e));
            }
            _ => {}
        }
        if !self.owned()? {
            let mark = self.mark()?;
            fs::create_dir(&mark).map_err(|e| failed(&mark, e))?;
        }
        Ok(self)
    }

    /// Returns the path of `.polaroid` in the folder.
    fn mark(&self) -> Result<PathBuf, Fault> {
        way(&self.folder, &[POLAROID_FOLDER], None).map_err(|e| failed(&self.folder, e))
    }
}

/// Returns the real `folder`, unless it is one of the folders that can never be the output folder.
fn allowed(
    folder: &Path,
    pipeline: &Path,
) -> Result<Output, Fault> {
    let folder = real(folder).map_err(|e| failed(folder, e))?;
    let pipeline = real(pipeline).map_err(|e| failed(pipeline, e))?;
    let home = std::env::home_dir().and_then(|home| real(&home).ok());
    let outer = folder
        .ancestors()
        .skip(1)
        .find(|above| fs::symlink_metadata(above.join(POLAROID_FOLDER)).is_ok());
    let why = if fs::symlink_metadata(&folder).is_ok_and(|found| !found.is_dir()) {
        "is a file or a link to nothing".to_owned()
    } else if home.as_ref() == Some(&folder) {
        "is the home folder".to_owned()
    } else if root(&folder) {
        "is the root of a file system".to_owned()
    } else if pipeline.starts_with(&folder) {
        "has the pipeline file in it".to_owned()
    } else if let Some(outer) = outer {
        format!("is inside the output folder `{}`", outer.display())
    } else {
        return Ok(Output { folder });
    };
    Err(refused(
        &folder,
        &format!("{why}, and cannot be the output folder"),
    ))
}

/// Checks whether `folder` is the root of a file system: it has no parent, or is on another device.
fn root(folder: &Path) -> bool {
    folder
        .parent()
        .is_none_or(|parent| device(folder).is_some_and(|own| Some(own) != device(parent)))
}

/// Returns the device of the file system that has `path`.
#[cfg(unix)]
fn device(path: &Path) -> Option<u64> {
    use std::os::unix::fs::MetadataExt;
    fs::metadata(path)
        .ok()
        .map(|found| found.dev())
}

/// Returns nothing: outside Unix a folder on another drive below a folder is not told apart.
#[cfg(not(unix))]
fn device(_: &Path) -> Option<u64> {
    None
}

/// Returns the real path of `path`: what exists of it resolved, and the names after that as given.
pub(crate) fn real(path: &Path) -> io::Result<PathBuf> {
    let path = path::absolute(path)?;
    match path.canonicalize() {
        Err(e) if e.kind() == ErrorKind::NotFound => {
            let (Some(parent), Some(name)) = (path.parent(), path.file_name()) else {
                return Err(e);
            };
            Ok(real(parent)?.join(name))
        }
        found => found,
    }
}

/// Makes a fault that says `path` is refused and why.
fn refused(
    path: &Path,
    why: &str,
) -> Fault {
    Fault::new(Stage::Run, format!("`{}` {why}", path.display()))
}

/// Makes a fault of an error of the file system at `path`.
fn failed(
    path: &Path,
    error: io::Error,
) -> Fault {
    refused(path, &format!("cannot be used: {error}"))
}
