//! The output directory: the one directory polaroid writes in, refused, taken or handed over.

use std::fs::{self, File, OpenOptions};
use std::io::{self, ErrorKind};
use std::path::{self, Path, PathBuf};

use polaroid_core::{Fault, POLAROID_DIRECTORY, Pipeline, Stage};

use crate::lock::lock;
use crate::way::way;

/// The output directory by its real path, which polaroid owns, and the real pipeline file.
#[derive(Clone, Debug)]
pub struct Output {
    directory: PathBuf,
    pipeline: PathBuf,
}

impl Output {
    /// Opens `directory` for the pipeline file `pipeline` if it is polaroid's, empty or missing.
    pub fn open(
        directory: &Path,
        pipeline: &Path,
    ) -> Result<Output, Fault> {
        let output = allowed(directory, pipeline)?;
        let empty = match fs::read_dir(&output.directory) {
            Ok(mut found) => found
                .next()
                .is_none(),
            Err(e) if e.kind() == ErrorKind::NotFound => true,
            Err(e) => return Err(failed(&output.directory, e)),
        };
        if output.owned()? || empty {
            output.marked()
        } else {
            Err(refused(
                &output.directory,
                "has files and no `.polaroid_run`, so it is not polaroid's: \
                 a person must hand it over first",
            ))
        }
    }

    /// Hands `directory` over to polaroid as `open` would take it, whatever it has in it.
    pub fn hand_over(
        directory: &Path,
        pipeline: &Path,
    ) -> Result<Output, Fault> {
        allowed(directory, pipeline)?.marked()
    }

    /// Returns the output directory `pipeline` names, in its pipeline's directory, or why not.
    pub fn named(pipeline: &Pipeline) -> Result<PathBuf, Fault> {
        let why = "the file names no output directory that can be used";
        match (
            pipeline.directory(),
            pipeline
                .faults()
                .next(),
        ) {
            (Some(directory), _) => Ok(pipeline
                .pipeline_directory()
                .join(directory)),
            (None, Some(fault)) => Err(fault.clone()),
            (None, None) => Err(Fault::new(Stage::Output, why)),
        }
    }

    /// Returns the real path of the directory.
    pub fn directory(&self) -> &Path {
        &self.directory
    }

    /// Returns the real path of the pipeline file the directory was opened for.
    pub fn pipeline(&self) -> &Path {
        &self.pipeline
    }

    /// Opens `.polaroid_run/log` through `way`, locks it while no other run has it, and empties it.
    pub fn log(&self) -> Result<File, Fault> {
        let log = lock(&self.directory, "log", OpenOptions::new().write(true))?;
        log.set_len(0)
            .map_err(|e| failed(&self.directory, e))?;
        Ok(log)
    }

    /// Checks whether the directory has `.polaroid_run`, and refuses one that is a link or a file.
    fn owned(&self) -> Result<bool, Fault> {
        let mark = self.mark()?;
        match fs::symlink_metadata(&mark) {
            Ok(found) if found.is_dir() => Ok(true),
            Ok(_) => Err(refused(
                &mark,
                "is a link or a file, where a directory must be",
            )),
            Err(e) if e.kind() == ErrorKind::NotFound => Ok(false),
            Err(e) => Err(failed(&mark, e)),
        }
    }

    /// Makes the directory if it is missing, and its `.polaroid_run` unless it has one.
    fn marked(self) -> Result<Output, Fault> {
        match fs::create_dir(&self.directory) {
            Err(e) if e.kind() == ErrorKind::NotFound => {
                let why = "cannot be made, as the directory above it does not exist";
                return Err(refused(&self.directory, why));
            }
            Err(e) if e.kind() != ErrorKind::AlreadyExists => {
                return Err(failed(&self.directory, e));
            }
            _ => {}
        }
        if !self.owned()? {
            let mark = self.mark()?;
            fs::create_dir(&mark).map_err(|e| failed(&mark, e))?;
        }
        Ok(self)
    }

    /// Returns the path of `.polaroid_run` in the directory.
    fn mark(&self) -> Result<PathBuf, Fault> {
        way(&self.directory, &[POLAROID_DIRECTORY], None).map_err(|e| failed(&self.directory, e))
    }
}

/// Returns the real `directory`, or why it can never be the output directory.
fn allowed(
    directory: &Path,
    pipeline: &Path,
) -> Result<Output, Fault> {
    let directory = real(directory).map_err(|e| failed(directory, e))?;
    let pipeline = real(pipeline).map_err(|e| failed(pipeline, e))?;
    let home = std::env::home_dir().and_then(|home| real(&home).ok());
    let outer = directory
        .ancestors()
        .skip(1)
        .find(|above| fs::symlink_metadata(above.join(POLAROID_DIRECTORY)).is_ok());
    let why = if fs::symlink_metadata(&directory).is_ok_and(|found| !found.is_dir()) {
        "is a file or a link to nothing".to_owned()
    } else if home.as_ref() == Some(&directory) {
        "is the home directory".to_owned()
    } else if root(&directory) {
        "is the root of a file system".to_owned()
    } else if pipeline.starts_with(&directory) {
        "has the pipeline file in it".to_owned()
    } else if let Some(outer) = outer {
        format!("is inside the output directory `{}`", outer.display())
    } else {
        return Ok(Output {
            directory,
            pipeline,
        });
    };
    Err(refused(
        &directory,
        &format!("{why}, and cannot be the output directory"),
    ))
}

/// Checks whether `directory` is a file system's root: it has no parent, or is on another device.
fn root(directory: &Path) -> bool {
    directory
        .parent()
        .is_none_or(|parent| device(directory).is_some_and(|own| Some(own) != device(parent)))
}

/// Returns the device of the file system that has `path`.
#[cfg(unix)]
fn device(path: &Path) -> Option<u64> {
    use std::os::unix::fs::MetadataExt;
    fs::metadata(path)
        .ok()
        .map(|found| found.dev())
}

/// Returns nothing: outside Unix a directory on another drive below a directory is not told apart.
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
    Fault::new(Stage::Output, format!("`{}` {why}", path.display()))
}

/// Makes a fault of an error of the file system at `path`.
fn failed(
    path: &Path,
    error: io::Error,
) -> Fault {
    refused(path, &format!("cannot be used: {error}"))
}
