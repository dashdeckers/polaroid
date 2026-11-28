//! The tests of trust: each one pins a rule of the handbook, and its name says the rule.

mod allowed;
mod forget;
mod save;
mod user;

use std::error::Error;
use std::fs::{self, File};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use polaroid_trust::{Allowed, User};

/// The result of a test: any error fails it.
type Result<T = ()> = std::result::Result<T, Box<dyn Error>>;

/// A new directory in the temporary directory, removed when dropped.
struct Scratch(PathBuf);

impl Scratch {
    /// Makes a new empty directory in the temporary directory, a different one on every call.
    fn new() -> Result<Scratch> {
        static CALLS: AtomicUsize = AtomicUsize::new(0);
        let call = CALLS.fetch_add(1, Ordering::Relaxed);
        let path =
            std::env::temp_dir().join(format!("polaroid-trust-{}-{call}", std::process::id()));
        fs::create_dir(&path)?;
        Ok(Scratch(path))
    }

    /// Returns the path of `relative` in the directory.
    fn path(
        &self,
        relative: &str,
    ) -> PathBuf {
        self.0
            .join(relative)
    }

    /// Writes `contents` into the file `relative`, making its directories, and returns its path.
    fn write(
        &self,
        relative: &str,
        contents: &str,
    ) -> Result<PathBuf> {
        let path = self.path(relative);
        fs::create_dir_all(
            path.parent()
                .ok_or("a file has a directory")?,
        )?;
        fs::write(&path, contents)?;
        Ok(path)
    }

    /// Returns the user whose user directory is `user` in the directory, not made yet.
    fn user(&self) -> Result<User> {
        let directory = self
            .path("user")
            .into_os_string();
        Ok(User::new(Some(directory), None, None)?)
    }

    /// Returns the libraries allowed in the user directory of `user`.
    fn allowed(&self) -> Result<Allowed> {
        Ok(self
            .user()?
            .allowed()?)
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).ok();
    }
}

/// Returns the time `seconds` after 1970.
fn time(seconds: u64) -> SystemTime {
    UNIX_EPOCH + Duration::from_secs(seconds)
}

/// Sets the modification time of the file at `path` to `time`.
fn touch(
    path: &Path,
    time: SystemTime,
) -> Result {
    Ok(File::options()
        .write(true)
        .open(path)?
        .set_modified(time)?)
}
