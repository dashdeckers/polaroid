//! The door: the only code that creates, moves aside, moves in and deletes targets, through `way`.

mod files;
mod swap;
mod target;

use std::fs::{self, File, OpenOptions};
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};

use polaroid_core::{Directory, Fault, NodeId, POLAROID_DIRECTORY, Stage, Writing};

use self::files::Files;
use self::target::Target;
use crate::lock::lock;
use crate::output::Output;
use crate::way::{create, remove, way};

/// The names of the directory where a run makes its new targets, made anew by each run.
const NEW: [&str; 2] = [POLAROID_DIRECTORY, "new"];

/// The names of the directory where old targets are moved aside, and kept until the run finishes.
const OLD: [&str; 2] = [POLAROID_DIRECTORY, "old"];

/// The output directory opened for one run: its lock, and the target of each writer.
pub(crate) struct Door {
    directory: PathBuf,
    targets: Vec<Target>,
    _lock: File,
}

impl Door {
    /// Takes the lock, checks every way and `old`, and makes `new` anew.
    pub(crate) fn open(
        output: &Output,
        writings: &[Writing],
    ) -> Result<Door, Fault> {
        let directory = output
            .directory()
            .to_path_buf();
        let lock = lock(&directory, "lock", OpenOptions::new().read(true))?;
        let targets = writings
            .iter()
            .map(|writing| Target::new(writing, &directory))
            .collect::<Result<Vec<Target>, Fault>>()?;
        old_is_empty(&directory)?;
        let failed = |e| {
            Fault::new(
                Stage::Output,
                format!("cannot make `.polaroid_run/new`: {e}"),
            )
        };
        let new = way(&directory, &NEW, None).map_err(failed)?;
        match remove(&new) {
            Err(e) if e.kind() != ErrorKind::NotFound => return Err(failed(e)),
            _ => fs::create_dir(&new).map_err(failed)?,
        }
        Ok(Door {
            directory,
            targets,
            _lock: lock,
        })
    }

    /// Creates the file of `writer`'s target in `new`, and returns it open.
    pub(crate) fn create_file(
        &self,
        writer: &NodeId,
    ) -> Result<File, Fault> {
        let target = self.target(writer)?;
        self.place(target)
            .and_then(|place| create(&place))
            .map_err(|e| target.cannot(e))
    }

    /// Makes the directory of `writer`'s target in `new`, for its block's files.
    pub(crate) fn create_directory(
        &self,
        writer: &NodeId,
    ) -> Result<Box<dyn Directory>, Fault> {
        let target = self.target(writer)?;
        let place = self
            .place(target)
            .and_then(|place| fs::create_dir(&place).map(|()| place))
            .map_err(|e| target.cannot(e))?;
        Ok(Box::new(Files(place)))
    }

    /// Returns the place of `target` in `new`, with its directories made.
    fn place(
        &self,
        target: &Target,
    ) -> io::Result<PathBuf> {
        way(
            &self.directory,
            &joined(&NEW, &target.names),
            Some(&mut Vec::new()),
        )
    }

    /// Returns the target of `writer`, or a fault of that node if it has none in this run.
    fn target(
        &self,
        writer: &NodeId,
    ) -> Result<&Target, Fault> {
        self.targets
            .iter()
            .find(|target| &target.writer == writer)
            .ok_or_else(|| Fault {
                node: Some(writer.clone()),
                ..Fault::new(Stage::Run, "has no target in this run")
            })
    }
}

impl Drop for Door {
    /// Removes `new` with all in it, and `old` only if it is empty.
    fn drop(&mut self) {
        if let Ok(new) = way(&self.directory, &NEW, None) {
            remove(&new).ok();
        }
        if let Ok(old) = way(&self.directory, &OLD, None) {
            fs::remove_dir(old).ok();
        }
    }
}

/// Refuses a run unless `.polaroid_run/old` is missing or an empty directory.
fn old_is_empty(directory: &Path) -> Result<(), Fault> {
    let failed = |e| {
        Fault::new(
            Stage::Output,
            format!("`.polaroid_run/old` cannot be used: {e}"),
        )
    };
    let old = way(directory, &OLD, None).map_err(failed)?;
    let empty = match fs::symlink_metadata(&old) {
        Err(e) if e.kind() == ErrorKind::NotFound => true,
        Ok(found) if found.is_dir() => fs::read_dir(&old)
            .map_err(failed)?
            .next()
            .is_none(),
        Ok(_) => {
            let why = "it is a link or a file, where a directory must be";
            return Err(failed(io::Error::other(why)));
        }
        Err(e) => return Err(failed(e)),
    };
    if empty {
        return Ok(());
    }
    let why = format!(
        "old targets of an earlier run are in `{}`: \
         a person must check them and empty that directory",
        old.display()
    );
    Err(Fault::new(Stage::Output, why))
}

/// Returns `head` followed by `names`.
fn joined(
    head: &[&str],
    names: &[String],
) -> Vec<String> {
    head.iter()
        .map(ToString::to_string)
        .chain(
            names
                .iter()
                .cloned(),
        )
        .collect()
}
