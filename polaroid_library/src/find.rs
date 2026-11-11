//! Finding plugins: the plugin directories in each plugins directory, their names and libraries.

use std::collections::BTreeMap;
use std::env::consts::DLL_EXTENSION;
use std::path::{Path, PathBuf, absolute};
use std::{fs, io};

use crate::exports::exports;

/// The rule of a plugin's and a kernel's name, as a refusal says it.
pub(crate) const RULE: &str = "it has lower-case letters, digits and `_`, and starts with a letter";

/// The reason a library directly in a plugins directory is not used.
const LOOSE: &str =
    "is not in a plugin directory: a library goes in a directory named after its plugin";

/// The plugins found in plugins directories, and the entries there that are not used.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Found {
    /// The plugins found, in name order; none of them is loaded.
    pub plugins: Vec<Plugin>,
    /// The entries not used, in the order of the directories given and then of their names.
    pub refused: Vec<Refused>,
}

/// A plugin that is found and not loaded: its name, its directory and its library.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Plugin {
    /// The plugin's name, which is the name of its directory.
    pub(crate) name: String,
    /// The plugin directory, as an absolute path.
    pub(crate) directory: PathBuf,
    /// The absolute path of the library, as the text Polars loads it by.
    pub(crate) library: String,
}

/// An entry that is not used as a plugin, and the reason in a sentence whose subject is the entry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Refused {
    /// A plugins directory, a plugin directory, or a library outside a plugin directory.
    pub path: PathBuf,
    /// The reason the entry is not used.
    pub reason: String,
}

impl Plugin {
    /// Returns the plugin's name, which is the name of its directory.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Returns the plugin directory, as an absolute path.
    pub fn directory(&self) -> &Path {
        &self.directory
    }
}

/// Finds the plugins in `directories`, the first to have a name winning it, and runs none of them.
pub fn find(directories: &[PathBuf]) -> Found {
    let mut found = Found {
        plugins: Vec::new(),
        refused: Vec::new(),
    };
    let mut taken = BTreeMap::new();
    for entry in directories
        .iter()
        .flat_map(|plugins| entries(plugins))
    {
        match entry.and_then(|path| plugin(path, &mut taken)) {
            Ok(Some(plugin)) => found
                .plugins
                .push(plugin),
            Ok(None) => {}
            Err(refused) => found
                .refused
                .push(refused),
        }
    }
    found
        .plugins
        .sort_by(|a, b| a.name.cmp(&b.name));
    found
}

/// Returns true if `text` follows `RULE`.
pub(crate) fn is_name(text: &str) -> bool {
    text.starts_with(|c: char| c.is_ascii_lowercase())
        && text
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
}

/// Returns the entries of the plugins directory `plugins`, none if it is missing, or why not.
fn entries(plugins: &Path) -> Vec<Result<PathBuf, Refused>> {
    match absolute(plugins).and_then(|plugins| listed(&plugins)) {
        Ok(paths) => paths
            .into_iter()
            .map(Ok)
            .collect(),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Vec::new(),
        Err(error) => vec![Err(Refused {
            path: plugins.to_path_buf(),
            reason: format!("cannot be read: {error}"),
        })],
    }
}

/// Returns the plugin at the entry `path`, none for a file that is no library, or why not.
fn plugin(
    path: PathBuf,
    taken: &mut BTreeMap<String, PathBuf>,
) -> Result<Option<Plugin>, Refused> {
    let result = match path.is_dir() {
        true => found_in(&path, taken).map(Some),
        false if library(&path) => Err(LOOSE.to_string()),
        false => Ok(None),
    };
    result.map_err(|reason| Refused { path, reason })
}

/// Returns the plugin in the plugin directory `path` and takes its name, or why it is none.
fn found_in(
    path: &Path,
    taken: &mut BTreeMap<String, PathBuf>,
) -> Result<Plugin, String> {
    let entry = path
        .file_name()
        .unwrap_or_default();
    let name = entry
        .to_str()
        .filter(|name| is_name(name))
        .ok_or_else(|| format!("`{}` is not a plugin name: {RULE}", entry.display()))?;
    if let Some(first) = taken.get(name) {
        return Err(format!(
            "is not used: the name `{name}` is taken by `{}`",
            first.display()
        ));
    }
    taken.insert(name.to_string(), path.to_path_buf());
    let library = only_library(path)?;
    exports(&library)?;
    let library = library
        .into_os_string()
        .into_string()
        .map_err(|_| "has a library whose path is not UTF-8".to_string())?;
    Ok(Plugin {
        name: name.to_string(),
        directory: path.to_path_buf(),
        library,
    })
}

/// Returns the one library in the plugin directory `directory`, or why there is not exactly one.
fn only_library(directory: &Path) -> Result<PathBuf, String> {
    let paths = listed(directory).map_err(|error| format!("cannot be read: {error}"))?;
    let libraries = paths
        .into_iter()
        .filter(|path| library(path))
        .collect::<Vec<_>>();
    match libraries.as_slice() {
        [library] => Ok(library.clone()),
        [] => Err(format!(
            "has no library: a plugin directory has one `.{DLL_EXTENSION}` file"
        )),
        more => Err(format!("has more than one library: {}", file_names(more))),
    }
}

/// Returns the entries of `directory` in name order, without hidden ones: those starting with `.`.
fn listed(directory: &Path) -> io::Result<Vec<PathBuf>> {
    let mut paths = fs::read_dir(directory)?
        .map(|entry| entry.map(|entry| entry.path()))
        .collect::<io::Result<Vec<_>>>()?;
    paths.retain(|path| {
        !path
            .file_name()
            .is_some_and(|name| {
                name.as_encoded_bytes()
                    .starts_with(b".")
            })
    });
    paths.sort();
    Ok(paths)
}

/// Returns true if `path` is a file, links followed, with the platform's library extension.
fn library(path: &Path) -> bool {
    path.is_file()
        && path
            .extension()
            .is_some_and(|extension| extension.eq_ignore_ascii_case(DLL_EXTENSION))
}

/// Returns the file names of `paths`, each in backticks, joined by commas.
fn file_names(paths: &[PathBuf]) -> String {
    paths
        .iter()
        .map(|path| {
            format!(
                "`{}`",
                path.file_name()
                    .unwrap_or_default()
                    .display()
            )
        })
        .collect::<Vec<_>>()
        .join(", ")
}
