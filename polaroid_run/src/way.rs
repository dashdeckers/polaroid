//! The one way to a path under the output directory: plain names, and no link or file on the way.

use std::fs::{self, File, OpenOptions};
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};

use polaroid_core::relative;

/// Joins `names` to `base`, refusing links and files; makes and notes directories in `made`.
pub(crate) fn way<N: AsRef<str>>(
    base: &Path,
    names: &[N],
    mut made: Option<&mut Vec<PathBuf>>,
) -> io::Result<PathBuf> {
    let Some((last, directories)) = names.split_last() else {
        return Err(io::Error::other("it names nothing"));
    };
    let mut path = base.to_path_buf();
    for (at, name) in directories
        .iter()
        .enumerate()
    {
        path.push(plain(name.as_ref())?);
        match (fs::symlink_metadata(&path), made.as_mut()) {
            (Ok(found), _) if found.is_dir() => {}
            (Ok(_), _) => {
                let shown: Vec<&str> = names
                    .iter()
                    .take(at + 1)
                    .map(AsRef::as_ref)
                    .collect();
                let why = format!(
                    "`{}` is a link or a file, where a directory must be",
                    shown.join("/")
                );
                return Err(io::Error::other(why));
            }
            (Err(e), _) if e.kind() != ErrorKind::NotFound => return Err(e),
            (Err(_), Some(made)) => {
                fs::create_dir(&path)?;
                made.push(path.clone());
            }
            (Err(_), None) => {}
        }
    }
    Ok(path.join(plain(last.as_ref())?))
}

/// Returns the names of `path` as written, refusing a path that would leave its directory.
pub(crate) fn names(path: &Path) -> io::Result<Vec<String>> {
    relative(path).map_err(|wrong| {
        io::Error::other(format!(
            "it {wrong}, and must be a relative path inside its directory"
        ))
    })
}

/// Creates the file at `path`, and refuses anything already there, even a link.
pub(crate) fn create(path: &Path) -> io::Result<File> {
    OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)
}

/// Removes what is at `path`: a directory with all in it, or a file or a link alone.
pub(crate) fn remove(path: &Path) -> io::Result<()> {
    if fs::symlink_metadata(path)?.is_dir() {
        fs::remove_dir_all(path)
    } else {
        fs::remove_file(path)
    }
}

/// Returns `name` if it is one plain name: not empty, `.` or `..`, and without `/` or `\`.
fn plain(name: &str) -> io::Result<&str> {
    if ["", ".", ".."].contains(&name) || name.contains(['/', '\\']) {
        Err(io::Error::other(format!("`{name}` is not one plain name")))
    } else {
        Ok(name)
    }
}
