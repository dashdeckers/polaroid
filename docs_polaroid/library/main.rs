//! The library's tests: each one pins a rule of the handbook, and its name says the rule.

mod call;
mod decided;
mod find;
mod groups;
mod load;
mod pipeline;
mod refused;
mod taken;
mod utils_groups;

use std::error::Error;
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};

use polaroid_library::{Found, Load, Loaded, Plugin, Refused, find};

use crate::shared::queries::{built, library_file};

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

/// The example library whose `describe` returns no rows.
const NO_ROWS: (&str, &str) = ("examples", "no_rows");

/// The example library that describes itself as built to abort on a panic.
const ABORTING: (&str, &str) = ("examples", "aborting");

/// The example library whose kernel `halves` says it keeps its input's type and returns floats.
const LYING: (&str, &str) = ("examples", "lying");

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

    /// Copies the library that cargo built to the file `relative`, making its directories.
    fn copy(
        &self,
        relative: &str,
        (directory, name): (&str, &str),
    ) -> Result<PathBuf> {
        let to = self.path(relative);
        fs::create_dir_all(
            to.parent()
                .ok_or("a file has a directory")?,
        )?;
        fs::copy(built(directory, name)?, &to)?;
        Ok(to)
    }

    /// Copies the library that cargo built into the directory `relative`, under its own file name.
    fn install(
        &self,
        relative: &str,
        library: (&str, &str),
    ) -> Result<PathBuf> {
        self.copy(&format!("{relative}/{}", library_file(library.1)), library)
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

/// Returns each of `plugins` with its load, all of them allowed.
fn loaded(plugins: Vec<Plugin>) -> Vec<(Plugin, Load)> {
    plugins
        .into_iter()
        .map(|plugin| {
            let load = plugin
                .load()
                .map_or_else(Load::Refused, Load::Loaded);
            (plugin, load)
        })
        .collect()
}

/// Returns the refusal of the entry `path` for `reason`, which would be the plugin `plugin`.
fn refused(
    path: PathBuf,
    reason: &str,
    plugin: Option<&str>,
) -> Refused {
    Refused {
        path,
        reason: reason.to_string(),
        plugin: plugin.map(str::to_string),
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

/// Returns the bytes of the library of `utils` with each `from` in them written as `to`, as long.
fn patched(
    from: &str,
    to: &str,
) -> Result<Vec<u8>> {
    if from.is_empty() || from.len() != to.len() {
        return Err(format!("`{from}` and `{to}` are not two texts of one length").into());
    }
    let mut bytes = fs::read(built("deps", "polaroid_utils")?)?;
    let starts = bytes
        .windows(from.len())
        .enumerate()
        .filter(|(_, window)| *window == from.as_bytes())
        .map(|(start, _)| start)
        .collect::<Vec<_>>();
    if starts.is_empty() {
        return Err(format!("the library of `utils` has no `{from}`").into());
    }
    for start in starts {
        if let Some(window) = bytes.get_mut(start..start + to.len()) {
            window.copy_from_slice(to.as_bytes());
        }
    }
    Ok(bytes)
}

/// Returns the bytes of the library of `utils` with `symbol` renamed, so that it is not exported.
fn without(symbol: &str) -> Result<Vec<u8>> {
    let renamed = symbol.replacen('_', "X", 1);
    patched(&format!("{symbol}\0"), &format!("{renamed}\0"))
}
