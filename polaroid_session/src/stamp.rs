//! Stamps: the files a glob matches or a path holds, each as the file system tells it apart.

use std::fs::{self, Metadata};
use std::io;
#[cfg(unix)]
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use glob::Pattern;

/// The files a read names, or why they cannot be listed.
pub(crate) type Stamp = Result<Vec<File>, String>;

/// A file with what tells it apart from another, or from itself after a change.
#[derive(PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct File {
    path: PathBuf,
    size: u64,
    modified: SystemTime,
    identity: Identity,
}

/// On Unix a file's device, inode and change time, which a rename over it or a new link changes.
#[cfg(unix)]
type Identity = (u64, u64, i64, i64);

/// Elsewhere a file is told apart by its path, size and modified time alone.
#[cfg(not(unix))]
type Identity = ();

/// How long before a stamp a file must have been modified for its contents to be certain.
const SETTLED: Duration = Duration::from_secs(2);

/// Returns the files of `source` in `directory`, none while one is not settled before now.
#[expect(
    clippy::disallowed_methods,
    reason = "a file is settled only against the time now"
)]
pub(crate) fn stamp(
    directory: &Path,
    source: &Path,
    glob: bool,
) -> Result<Option<Vec<File>>, String> {
    let now = SystemTime::now();
    let mut todo = match glob {
        true => matched(directory, source)?,
        false => vec![directory.join(source)],
    };
    let mut found = Vec::new();
    while let Some(path) = todo.pop() {
        let meta = fs::metadata(&path).map_err(said(&path))?;
        if meta.is_dir() {
            if !glob {
                for entry in fs::read_dir(&path).map_err(said(&path))? {
                    todo.push(
                        entry
                            .map_err(said(&path))?
                            .path(),
                    );
                }
            }
            continue;
        }
        let modified = meta
            .modified()
            .map_err(said(&path))?;
        if !now
            .duration_since(modified)
            .is_ok_and(|age| age >= SETTLED)
        {
            return Ok(None);
        }
        found.push(File {
            path,
            size: meta.len(),
            modified,
            identity: identity(&meta),
        });
    }
    found.sort();
    Ok(Some(found))
}

/// Returns the device, the inode and the change time of the file of `meta`.
#[cfg(unix)]
fn identity(meta: &Metadata) -> Identity {
    (meta.dev(), meta.ino(), meta.ctime(), meta.ctime_nsec())
}

/// Returns nothing: elsewhere the path, the size and the modified time are the whole stamp.
#[cfg(not(unix))]
fn identity(_: &Metadata) -> Identity {}

/// Returns the paths the glob `source` matches, joined to `directory` as the core joins it.
fn matched(
    directory: &Path,
    source: &Path,
) -> Result<Vec<PathBuf>, String> {
    let pattern = match directory.to_str() {
        Some(text) => PathBuf::from(Pattern::escape(text)).join(source),
        None => directory.join(source),
    };
    glob::glob(&pattern.to_string_lossy())
        .map_err(|e| e.to_string())?
        .map(|path| path.map_err(|e| e.to_string()))
        .collect()
}

/// Returns a function that says an error of `path` with the path first.
fn said(path: &Path) -> impl Fn(io::Error) -> String {
    move |e| format!("{}: {e}", path.display())
}
