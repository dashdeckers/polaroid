//! Finding plugins: the plugin directories in each plugins directory, their libraries and groups.

use std::collections::BTreeMap;
use std::env::consts::DLL_EXTENSION;
use std::fs::{self, Metadata};
use std::io;
use std::path::{Path, PathBuf, absolute};

use crate::exports::exports;
use crate::groups::groups;
use crate::plugin::{Found, Plugin, RULE, Refused, is_name};

/// Finds the plugins in `directories`, the first to have a name winning it, and runs none of them.
pub fn find(directories: &[PathBuf]) -> Found {
    let mut found = Found {
        plugins: Vec::new(),
        groups: BTreeMap::new(),
        refused: Vec::new(),
    };
    let mut taken = BTreeMap::new();
    for entry in once(directories)
        .iter()
        .flat_map(|plugins| entries(plugins))
    {
        if let Err(refused) = entry.and_then(|path| plugin(path, &mut taken, &mut found)) {
            found
                .refused
                .push(refused);
        }
    }
    found
        .plugins
        .sort_by(|a, b| a.name.cmp(&b.name));
    found
}

/// Returns `directories` as absolute paths, each once, in the order given.
fn once(directories: &[PathBuf]) -> Vec<PathBuf> {
    let mut once = Vec::new();
    for directory in directories {
        let directory = absolute(directory).unwrap_or_else(|_| directory.clone());
        if !once.contains(&directory) {
            once.push(directory);
        }
    }
    once
}

/// Returns the entries of the plugins directory `plugins`, none if it is missing, or why not.
fn entries(plugins: &Path) -> Vec<Result<PathBuf, Refused>> {
    match listed(plugins) {
        Ok(paths) => paths
            .into_iter()
            .map(Ok)
            .collect(),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Vec::new(),
        Err(error) => vec![Err(Refused {
            path: plugins.to_path_buf(),
            reason: format!("cannot be read: {error}"),
            plugin: None,
        })],
    }
}

/// Adds the plugin at the entry `path` to `found`, none for a file that is no library, or why not.
fn plugin(
    path: PathBuf,
    taken: &mut BTreeMap<String, PathBuf>,
    found: &mut Found,
) -> Result<(), Refused> {
    let result = match fs::metadata(&path) {
        Err(error) => Err(format!("cannot be read: {error}")),
        Ok(metadata) if metadata.is_dir() => found_in(&path, taken, found),
        Ok(metadata) if library(&path, &metadata) => Err(
            "is not in a plugin directory: a library goes in a directory named after its plugin"
                .to_string(),
        ),
        Ok(_) => Ok(()),
    };
    let plugin = path
        .file_name()
        .and_then(|name| name.to_str())
        .filter(|name| is_name(name))
        .map(str::to_string);
    result.map_err(|reason| Refused {
        path,
        reason,
        plugin,
    })
}

/// Adds the plugin in the plugin directory `path` to `found` and takes its name, or why it is none.
fn found_in(
    path: &Path,
    taken: &mut BTreeMap<String, PathBuf>,
    found: &mut Found,
) -> Result<(), String> {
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
    let library = only_library(path)?
        .map(|library| {
            exports(&library)?;
            library
                .into_os_string()
                .into_string()
                .map_err(|_| "has a library whose path is not UTF-8".to_string())
        })
        .transpose()?;
    let directory = path.join("groups");
    let has_groups = fs::metadata(&directory).is_ok_and(|metadata| metadata.is_dir());
    let (kept, refused) = match (&library, has_groups) {
        (None, false) => {
            return Err(format!(
                "has no library and no groups: a plugin directory has one `.{DLL_EXTENSION}` file, \
             a directory `groups`, or both"
            ));
        }
        (_, true) => groups(&directory, name),
        (Some(_), false) => (Vec::new(), Vec::new()),
    };
    found
        .plugins
        .extend(library.map(|library| Plugin {
            name: name.to_string(),
            directory: path.to_path_buf(),
            library,
        }));
    found
        .groups
        .insert(name.to_string(), kept);
    found
        .refused
        .extend(refused);
    Ok(())
}

/// Returns the library in the plugin directory `directory`, none if it has none, or why not one.
fn only_library(directory: &Path) -> Result<Option<PathBuf>, String> {
    let paths = listed(directory).map_err(|error| format!("cannot be read: {error}"))?;
    let libraries = paths
        .into_iter()
        .filter(|path| fs::metadata(path).is_ok_and(|metadata| library(path, &metadata)))
        .collect::<Vec<_>>();
    match libraries.as_slice() {
        [library] => Ok(Some(library.clone())),
        [] => Ok(None),
        more => Err(format!("has more than one library: {}", file_names(more))),
    }
}

/// Returns the entries of `directory` in name order, without hidden ones: those starting with `.`.
pub(crate) fn listed(directory: &Path) -> io::Result<Vec<PathBuf>> {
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
fn library(
    path: &Path,
    metadata: &Metadata,
) -> bool {
    metadata.is_file()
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
