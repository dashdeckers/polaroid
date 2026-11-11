//! The library's tests: each one pins a rule of the handbook, and its name says the rule.

mod call;
mod find;
mod load;
mod refused;

use std::env::consts::{DLL_PREFIX, DLL_SUFFIX};
use std::error::Error;
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};

use polaroid_library::{Found, Loaded, Refused, find};

use crate::shared::queries::built;

/// The helpers that the tests of kernel libraries share, read from their own file.
#[path = "../plugin"]
mod shared {
    pub mod queries;
}

/// The result of a test: any error fails it.
type Result<T = ()> = std::result::Result<T, Box<dyn Error>>;

/// The library of `polaroid_utils`, which describes itself as the plugin `utils`.
const UTILS: (&str, &str) = ("deps", "polaroid_utils");

/// The example library of one kernel that panics, which does not describe itself.
const PANICKING: (&str, &str) = ("examples", "panicking");

/// The example library that describes itself as built with Polars 0.54.0.
const ANOTHER_POLARS: (&str, &str) = ("examples", "another_polars");

/// The contents of a file that is named like a library and is not one.
const TEXT: &str = "a text file, which is not a library";

/// A new directory in the temporary directory, with two plugins directories, removed when dropped.
struct Scratch(PathBuf);

impl Scratch {
    /// Makes a new empty directory in the temporary directory, a different one on every call.
    fn new() -> Result<Scratch> {
        static CALLS: AtomicUsize = AtomicUsize::new(0);
        let call = CALLS.fetch_add(1, Ordering::Relaxed);
        let path =
            std::env::temp_dir().join(format!("polaroid-library-{}-{call}", std::process::id()));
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

    /// Writes `contents` into the file `relative`, making its directories.
    fn write(
        &self,
        relative: &str,
        contents: impl AsRef<[u8]>,
    ) -> Result {
        let path = self.path(relative);
        fs::create_dir_all(
            path.parent()
                .ok_or("a file has a directory")?,
        )?;
        Ok(fs::write(path, contents)?)
    }

    /// Copies the library that cargo built into the directory `relative`, under its own file name.
    fn install(
        &self,
        relative: &str,
        (directory, name): (&str, &str),
    ) -> Result<PathBuf> {
        let from = built(directory, name)?;
        let to = self
            .path(relative)
            .join(
                from.file_name()
                    .ok_or("a library has a file name")?,
            );
        fs::create_dir_all(self.path(relative))?;
        fs::copy(from, &to)?;
        Ok(to)
    }

    /// Finds the plugins in the plugins directories `first/plugins` and then `second/plugins`.
    fn find(&self) -> Found {
        find(&[
            self.path("first/plugins"),
            self.path("second/plugins"),
        ])
    }

    /// Finds the plugins and loads the one named `name`.
    fn load(
        &self,
        name: &str,
    ) -> Result<Loaded> {
        let found = self.find();
        let plugin = found
            .plugins
            .iter()
            .find(|plugin| plugin.name() == name)
            .ok_or("the plugin is not found")?;
        plugin
            .load()
            .map_err(|refused| {
                refused
                    .reason
                    .into()
            })
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).ok();
    }
}

/// Returns the file name of the library `name` on this platform: `libname.so` on Linux.
fn library(name: &str) -> String {
    format!("{DLL_PREFIX}{name}{DLL_SUFFIX}")
}

/// Returns the refusal of `path` for `reason`.
fn refused(
    path: PathBuf,
    reason: &str,
) -> Refused {
    Refused {
        path,
        reason: reason.to_string(),
    }
}

/// Returns the names of the plugins found.
fn names(found: &Found) -> Vec<&str> {
    found
        .plugins
        .iter()
        .map(|plugin| plugin.name())
        .collect()
}

/// Returns the directories of the plugins found, and the paths of what is refused.
fn seen(found: &Found) -> (Vec<PathBuf>, Vec<PathBuf>) {
    let directories = found
        .plugins
        .iter()
        .map(|plugin| {
            plugin
                .directory()
                .to_path_buf()
        });
    let refused = found
        .refused
        .iter()
        .map(|refused| refused.path.clone());
    (directories.collect(), refused.collect())
}
